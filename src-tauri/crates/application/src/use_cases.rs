//! Casos de uso. Cada uno es un struct pequeno que recibe sus puertos por
//! constructor y expone `execute`. Los comandos Tauri solo deben llamar aqui.

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use xair_domain::{
    BusId, ChannelColor, ChannelId, ChannelName, Fader, Gain, MeterBlock, MeterFrame, MixerInfo,
    Mute, Output, OutputKind, Pan, Param, ParamBlock, RecallScope, Route, ScopeItem, ScopePreset,
    SendTap, Setting, SnapshotId, SnapshotName, BUSES,
};

use crate::{AppError, DiscoveryPort, MixerEvent, MixerPort, PortError};

/// Spec: `specs/001-discovery`.
#[derive(Debug)]
pub struct DiscoverMixers<D> {
    discovery: Arc<D>,
}

impl<D: DiscoveryPort> DiscoverMixers<D> {
    pub fn new(discovery: Arc<D>) -> Self {
        Self { discovery }
    }

    /// Devuelve los mezcladores encontrados, sin duplicados (por IP) y
    /// ordenados por IP para que la lista sea estable entre busquedas.
    pub async fn execute(&self, timeout: Duration) -> Result<Vec<MixerInfo>, AppError> {
        if timeout.is_zero() {
            return Err(AppError::InvalidInput("discovery timeout must be > 0"));
        }
        let mut mixers = self.discovery.discover(timeout).await?;
        mixers.sort_by_key(MixerInfo::ip);
        mixers.dedup_by_key(|m| m.ip());
        Ok(mixers)
    }
}

/// Spec: `specs/052-conexion-manual` (RF-4, RF-5).
#[derive(Debug)]
pub struct FindMixer<D> {
    discovery: Arc<D>,
}

impl<D: DiscoveryPort> FindMixer<D> {
    pub fn new(discovery: Arc<D>) -> Self {
        Self { discovery }
    }

    /// El mezclador que responde en `ip`, o `None` si no hay ninguno.
    pub async fn execute(
        &self,
        ip: IpAddr,
        timeout: Duration,
    ) -> Result<Option<MixerInfo>, AppError> {
        if timeout.is_zero() {
            return Err(AppError::InvalidInput("discovery timeout must be > 0"));
        }
        Ok(self.discovery.probe(ip, timeout).await?)
    }
}

#[derive(Debug)]
pub struct SetChannelFader<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetChannelFader<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self, channel: ChannelId, fader: Fader) -> Result<(), AppError> {
        self.mixer.set_fader(channel, fader).await?;
        Ok(())
    }

    /// Variante en dB (lo que vera el usuario). Aplica la curva del dominio.
    pub async fn execute_db(&self, channel: ChannelId, db: f32) -> Result<Fader, AppError> {
        let fader = Fader::from_db(db)?;
        self.mixer.set_fader(channel, fader).await?;
        Ok(fader)
    }
}

#[derive(Debug)]
pub struct ToggleMute<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> ToggleMute<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Lee el estado actual, lo invierte y devuelve el nuevo estado.
    pub async fn execute(&self, channel: ChannelId) -> Result<Mute, AppError> {
        let current = self.mixer.get_mute(channel).await?;
        let next = current.toggled();
        self.mixer.set_mute(channel, next).await?;
        Ok(next)
    }
}

/// Previo de una entrada.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Preamp {
    pub gain: Gain,
    pub phantom: bool,
}

/// Si la tira usa el previo de su mismo numero. Con el routing cambiado no se
/// sabe a que entrada fisica iria la ganancia o los 48 V, asi que no se toca.
pub(crate) async fn uses_own_preamp<M: MixerPort>(
    mixer: &M,
    channel: ChannelId,
) -> Result<bool, AppError> {
    let Some(number) = channel.preamp() else {
        return Ok(false);
    };
    Ok(mixer.get_input_source(channel).await? == number - 1)
}

pub(crate) async fn require_own_preamp<M: MixerPort>(
    mixer: &M,
    channel: ChannelId,
) -> Result<(), AppError> {
    if uses_own_preamp(mixer, channel).await? {
        Ok(())
    } else {
        Err(AppError::InvalidInput(
            "this strip does not use its own preamp",
        ))
    }
}

/// Estado actual de un canal leido del mezclador.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelSnapshot {
    pub fader: Fader,
    pub mute: Mute,
    pub name: ChannelName,
    pub color: ChannelColor,
    /// `None` si la tira no tiene paneo o la mesa no lo dice.
    pub pan: Option<Pan>,
    /// `None` si la tira no tiene solo.
    pub solo: Option<bool>,
    /// Bus enlazado con su pareja (spec 016).
    pub linked: bool,
    /// `None` si la tira no tiene previo o no usa el suyo por defecto.
    pub preamp: Option<Preamp>,
}

/// Spec: `specs/002-channel-control` (RF-3).
#[derive(Debug)]
pub struct GetChannelState<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> GetChannelState<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Fader y mute son imprescindibles. En las tiras que no son entradas, cuyas
    /// direcciones no estan todas comprobadas, lo demas se rellena con valores
    /// vacios si la mesa no responde.
    pub async fn execute(&self, channel: ChannelId) -> Result<ChannelSnapshot, AppError> {
        let fader = self.mixer.get_fader(channel).await?;
        let mute = self.mixer.get_mute(channel).await?;
        let optional = !channel.is_input();
        let name = match self.mixer.get_name(channel).await {
            Err(PortError::Timeout) if optional => ChannelName::new("")?,
            other => other?,
        };
        let color = match self.mixer.get_color(channel).await {
            Err(PortError::Timeout) if optional => ChannelColor::default(),
            other => other?,
        };
        let pan = if channel.has_pan() {
            match self.mixer.get_pan(channel).await {
                Err(PortError::Timeout) if optional => None,
                other => Some(other?),
            }
        } else {
            None
        };
        let solo = if channel.has_solo() {
            Some(self.mixer.get_solo(channel).await?)
        } else {
            None
        };
        let linked = if channel.stereo_pair().is_some() {
            match self.mixer.get_stereo_link(channel).await {
                Err(PortError::Timeout) => false,
                other => other?,
            }
        } else {
            false
        };
        let preamp = if uses_own_preamp(self.mixer.as_ref(), channel).await? {
            Some(Preamp {
                gain: self.mixer.get_gain(channel).await?,
                phantom: self.mixer.get_phantom(channel).await?,
            })
        } else {
            None
        };
        Ok(ChannelSnapshot {
            fader,
            mute,
            name,
            color,
            pan,
            solo,
            linked,
            preamp,
        })
    }
}

/// Spec: `specs/017-master-lr`. El estado de toda la mesa.
#[derive(Debug)]
pub struct GetStrips<M> {
    state: GetChannelState<M>,
}

impl<M: MixerPort> GetStrips<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self {
            state: GetChannelState::new(mixer),
        }
    }

    /// Las entradas tienen que responder todas. Cualquier otra tira que no
    /// conteste se omite, para no dejar sin conexion por una direccion que la
    /// mesa no tenga.
    pub async fn execute(&self) -> Result<Vec<(ChannelId, ChannelSnapshot)>, AppError> {
        let mut out = Vec::new();
        for channel in ChannelId::strips() {
            match self.state.execute(channel).await {
                Err(AppError::Port(PortError::Timeout)) if !channel.is_input() => {}
                other => out.push((channel, other?)),
            }
        }
        Ok(out)
    }
}

/// Spec: `specs/002-channel-control` (RF-6). Envuelve el puerto para que la
/// capa Tauri no llame a puertos directamente.
#[derive(Debug)]
pub struct NextMixerEvent<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> NextMixerEvent<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self) -> Result<MixerEvent, AppError> {
        Ok(self.mixer.next_event().await?)
    }
}

/// Spec: `specs/012-nombre-color`.
#[derive(Debug)]
pub struct SetChannelName<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetChannelName<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Valida el nombre (12 caracteres, sin controles) y lo envia.
    pub async fn execute(&self, channel: ChannelId, name: &str) -> Result<(), AppError> {
        let name = ChannelName::new(name)?;
        self.mixer.set_name(channel, name).await?;
        Ok(())
    }
}

/// Spec: `specs/012-nombre-color`.
#[derive(Debug)]
pub struct SetChannelColor<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetChannelColor<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self, channel: ChannelId, color: u8) -> Result<(), AppError> {
        let color = ChannelColor::new(color)?;
        self.mixer.set_color(channel, color).await?;
        Ok(())
    }
}

/// Spec: `specs/013-paneo`.
#[derive(Debug)]
pub struct SetChannelPan<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetChannelPan<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self, channel: ChannelId, value: f32) -> Result<(), AppError> {
        let pan = Pan::new(value)?;
        self.mixer.set_pan(channel, pan).await?;
        Ok(())
    }
}

/// Spec: `specs/014-solo`.
#[derive(Debug)]
pub struct SetSolo<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetSolo<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self, channel: ChannelId, on: bool) -> Result<(), AppError> {
        if !channel.has_solo() {
            return Err(AppError::InvalidInput("this strip has no solo"));
        }
        self.mixer.set_solo(channel, on).await?;
        Ok(())
    }
}

/// Spec: `specs/014-solo`.
#[derive(Debug)]
pub struct ClearSolos<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> ClearSolos<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self) -> Result<(), AppError> {
        self.mixer.clear_solos().await?;
        Ok(())
    }
}

/// Spec: `specs/015-previo`.
#[derive(Debug)]
pub struct SetGain<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetGain<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Devuelve la ganancia que se ha enviado (redondeada al paso de la mesa).
    pub async fn execute(&self, channel: ChannelId, db: f32) -> Result<Gain, AppError> {
        let gain = Gain::from_db(db)?;
        require_own_preamp(self.mixer.as_ref(), channel).await?;
        self.mixer.set_gain(channel, gain).await?;
        Ok(gain)
    }
}

/// Spec: `specs/015-previo`.
#[derive(Debug)]
pub struct SetPhantom<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetPhantom<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self, channel: ChannelId, on: bool) -> Result<(), AppError> {
        require_own_preamp(self.mixer.as_ref(), channel).await?;
        self.mixer.set_phantom(channel, on).await?;
        Ok(())
    }
}

fn require_sends(channel: ChannelId) -> Result<(), AppError> {
    if channel.has_sends() {
        Ok(())
    } else {
        Err(AppError::InvalidInput("this strip has no sends"))
    }
}

/// Spec: `specs/027-envios`.
#[derive(Debug)]
pub struct SetSendLevel<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetSendLevel<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(
        &self,
        channel: ChannelId,
        bus: BusId,
        level: Fader,
    ) -> Result<(), AppError> {
        require_sends(channel)?;
        self.mixer.set_send_level(channel, bus, level).await?;
        Ok(())
    }
}

/// Spec: `specs/027-envios`.
#[derive(Debug)]
pub struct SetSendTap<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetSendTap<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self, channel: ChannelId, bus: BusId, tap: u8) -> Result<(), AppError> {
        let tap = SendTap::from_index(tap)?;
        require_sends(channel)?;
        self.mixer.set_send_tap(channel, bus, tap).await?;
        Ok(())
    }
}

/// Envio de una tira a un bus.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SendState {
    pub channel: ChannelId,
    pub bus: BusId,
    pub level: Fader,
    pub tap: SendTap,
}

/// Spec: `specs/027-envios`. Los envios se leen cuando se van a ver, no al
/// conectar: son cientos de consultas.
#[derive(Debug)]
pub struct GetSends<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> GetSends<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Lo que manda una tira a cada uno de los 6 buses.
    pub async fn of_channel(&self, channel: ChannelId) -> Result<Vec<SendState>, AppError> {
        require_sends(channel)?;
        let mut out = Vec::new();
        for number in 1..=BUSES {
            out.extend(self.read(channel, BusId::new(number)?).await?);
        }
        Ok(out)
    }

    /// Lo que manda cada tira a un bus.
    pub async fn to_bus(&self, bus: BusId) -> Result<Vec<SendState>, AppError> {
        let mut out = Vec::new();
        for channel in ChannelId::strips().filter(|c| c.has_sends()) {
            out.extend(self.read(channel, bus).await?);
        }
        Ok(out)
    }

    /// Como en `GetStrips`: las entradas tienen que responder; lo demas, si no
    /// contesta, se omite.
    async fn read(&self, channel: ChannelId, bus: BusId) -> Result<Option<SendState>, AppError> {
        let read = async {
            Ok::<_, PortError>(SendState {
                channel,
                bus,
                level: self.mixer.get_send_level(channel, bus).await?,
                tap: self.mixer.get_send_tap(channel, bus).await?,
            })
        };
        match read.await {
            Ok(send) => Ok(Some(send)),
            Err(PortError::Timeout) if !channel.is_input() => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
}

/// Spec: `specs/030-medidores` (RF-1).
#[derive(Debug)]
pub struct WatchMeters<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> WatchMeters<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Pide solo estos bloques. Vacio = ninguno.
    pub async fn execute(&self, mut blocks: Vec<MeterBlock>) -> Result<(), AppError> {
        blocks.sort();
        blocks.dedup();
        self.mixer.watch_meters(blocks).await?;
        Ok(())
    }
}

/// Spec: `specs/075-espectro`.
#[derive(Debug)]
pub struct AnalyzeStrip<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> AnalyzeStrip<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self, channel: ChannelId) -> Result<(), AppError> {
        self.mixer.set_analyzer(channel).await?;
        Ok(())
    }
}

/// Spec: `specs/030-medidores` (RF-3).
#[derive(Debug)]
pub struct NextMeters<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> NextMeters<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self) -> Result<MeterFrame, AppError> {
        Ok(self.mixer.next_meters().await?)
    }
}

/// Spec: `specs/022-low-cut`.
#[derive(Debug)]
pub struct SetParam<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetParam<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self, channel: ChannelId, setting: Setting) -> Result<(), AppError> {
        if !Param::all(channel).contains(&setting.param()) {
            return Err(AppError::InvalidInput("this strip has no such parameter"));
        }
        self.mixer.set_param(channel, setting).await?;
        Ok(())
    }
}

/// Spec: `specs/022-low-cut`. Los parametros se leen cuando se van a ver.
#[derive(Debug)]
pub struct GetParams<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> GetParams<M> {
    /// Parametros sin respuesta tras los que se deja de preguntar: cada uno
    /// cuesta mas de un segundo.
    const MAX_MISSING: usize = 2;

    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Los de un bloque de la tira. Las direcciones no estan todas comprobadas:
    /// lo que la mesa no conteste se omite. Si no contesta a nada, es un error.
    pub async fn execute(
        &self,
        channel: ChannelId,
        block: ParamBlock,
    ) -> Result<Vec<Setting>, AppError> {
        let mut out = Vec::new();
        let mut missing = 0;
        for param in Param::in_block(channel, block) {
            match self.mixer.get_param(channel, param).await {
                Ok(setting) => out.push(setting),
                Err(PortError::Timeout) => {
                    missing += 1;
                    if missing >= Self::MAX_MISSING {
                        break;
                    }
                }
                Err(e) => return Err(e.into()),
            }
        }
        if out.is_empty() && missing > 0 {
            return Err(PortError::Timeout.into());
        }
        Ok(out)
    }
}

/// Un hueco de escena.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub id: SnapshotId,
    pub name: SnapshotName,
}

/// Spec: `specs/043-snapshots`.
#[derive(Debug)]
pub struct GetSnapshots<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> GetSnapshots<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Todos los huecos, tambien los vacios.
    pub async fn execute(&self) -> Result<Vec<Snapshot>, AppError> {
        let mut out = Vec::new();
        for id in SnapshotId::all() {
            let name = self.mixer.get_snapshot_name(id).await?;
            out.push(Snapshot { id, name });
        }
        Ok(out)
    }
}

/// Spec: `specs/043-snapshots`.
#[derive(Debug)]
pub struct GetCurrentSnapshot<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> GetCurrentSnapshot<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self) -> Result<Option<Snapshot>, AppError> {
        let Some(id) = self.mixer.get_current_snapshot().await? else {
            return Ok(None);
        };
        let name = self.mixer.get_snapshot_name(id).await?;
        Ok(Some(Snapshot { id, name }))
    }
}

/// Spec: `specs/043-snapshots`.
#[derive(Debug)]
pub struct LoadSnapshot<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> LoadSnapshot<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Un hueco sin nombre se da por vacio y no se carga: dejaria la mesa en un
    /// estado que nadie ha guardado.
    pub async fn execute(&self, id: SnapshotId) -> Result<(), AppError> {
        if self.mixer.get_snapshot_name(id).await?.is_empty() {
            return Err(AppError::InvalidInput("this snapshot is empty"));
        }
        self.mixer.load_snapshot(id).await?;
        Ok(())
    }
}

/// Spec: `specs/043-snapshots`.
#[derive(Debug)]
pub struct SaveSnapshot<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SaveSnapshot<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Devuelve el nombre que queda en el hueco: la mesa no confirma al guardar.
    pub async fn execute(
        &self,
        id: SnapshotId,
        name: SnapshotName,
    ) -> Result<SnapshotName, AppError> {
        if name.is_empty() {
            return Err(AppError::InvalidInput("a snapshot needs a name"));
        }
        self.mixer.save_snapshot(id, name).await?;
        Ok(self.mixer.get_snapshot_name(id).await?)
    }
}

/// Spec: `specs/044-gestionar-snapshots`.
#[derive(Debug)]
pub struct RenameSnapshot<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> RenameSnapshot<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Devuelve el nombre que queda. Un hueco vacio con nombre pareceria una
    /// escena.
    pub async fn execute(
        &self,
        id: SnapshotId,
        name: SnapshotName,
    ) -> Result<SnapshotName, AppError> {
        if name.is_empty() {
            return Err(AppError::InvalidInput("a snapshot needs a name"));
        }
        if self.mixer.get_snapshot_name(id).await?.is_empty() {
            return Err(AppError::InvalidInput("this snapshot is empty"));
        }
        self.mixer.rename_snapshot(id, name).await?;
        Ok(self.mixer.get_snapshot_name(id).await?)
    }
}

/// Spec: `specs/044-gestionar-snapshots`.
#[derive(Debug)]
pub struct DeleteSnapshot<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> DeleteSnapshot<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Devuelve el nombre que queda: vacio si se ha borrado.
    pub async fn execute(&self, id: SnapshotId) -> Result<SnapshotName, AppError> {
        self.mixer.delete_snapshot(id).await?;
        Ok(self.mixer.get_snapshot_name(id).await?)
    }
}

/// Enlaza o suelta una pareja estereo (spec 058).
#[derive(Debug)]
pub struct SetStereoLink<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetStereoLink<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self, channel: ChannelId, linked: bool) -> Result<(), AppError> {
        if channel.stereo_pair().is_none() {
            return Err(AppError::InvalidInput("this strip has no stereo pair"));
        }
        self.mixer.set_stereo_link(channel, linked).await?;
        Ok(())
    }
}

/// Spec: `specs/055-salidas`. Lo que sale por las salidas de un tipo.
#[derive(Debug)]
pub struct GetRoutes<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> GetRoutes<M> {
    /// Como en [`GetParams`]: cada falta cuesta mas de un segundo.
    const MAX_MISSING: usize = 2;

    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Las que la mesa no conteste se omiten. Si no contesta a ninguna, es un
    /// error.
    pub async fn execute(&self, kind: OutputKind) -> Result<Vec<Route>, AppError> {
        let mut out = Vec::new();
        let mut missing = 0;
        for output in Output::all(kind) {
            match self.mixer.get_route(output).await {
                Ok(route) => out.push(route),
                Err(PortError::Timeout) => {
                    missing += 1;
                    if missing >= Self::MAX_MISSING {
                        break;
                    }
                }
                Err(e) => return Err(e.into()),
            }
        }
        if out.is_empty() && missing > 0 {
            return Err(PortError::Timeout.into());
        }
        Ok(out)
    }
}

/// Spec: `specs/055-salidas`.
#[derive(Debug)]
pub struct SetRoute<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetRoute<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn execute(&self, route: Route) -> Result<(), AppError> {
        self.mixer.set_route(route).await?;
        Ok(())
    }
}

/// Spec: `specs/045-alcance-recuperacion` (RF-1 y RF-5).
#[derive(Debug)]
pub struct GetRecallScope<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> GetRecallScope<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// `None` si la mesa contesta algo que no es un alcance.
    pub async fn execute(&self, id: SnapshotId) -> Result<Option<RecallScope>, AppError> {
        Ok(self.mixer.get_recall_scope(id).await?)
    }
}

/// Un cambio de alcance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeEdit {
    Item(ScopeItem, bool),
    Preset(ScopePreset),
}

/// Spec: `specs/045-alcance-recuperacion` (RF-2 a RF-4).
#[derive(Debug)]
pub struct SetRecallScope<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> SetRecallScope<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Devuelve lo que se ha pedido y lo que ha quedado en la mesa.
    pub async fn execute(
        &self,
        id: SnapshotId,
        edit: ScopeEdit,
    ) -> Result<(RecallScope, Option<RecallScope>), AppError> {
        let wanted = match edit {
            ScopeEdit::Preset(preset) => RecallScope::preset(preset),
            ScopeEdit::Item(item, on) => {
                // Solo sobre lo que hay: escribir a ciegas tocaria las demas marcas.
                let mut scope = self
                    .mixer
                    .get_recall_scope(id)
                    .await?
                    .ok_or(AppError::InvalidInput("the mixer reports no recall scope"))?;
                scope.set(item, on);
                scope
            }
        };
        self.mixer.set_recall_scope(id, wanted).await?;
        Ok((wanted, self.mixer.get_recall_scope(id).await?))
    }
}
