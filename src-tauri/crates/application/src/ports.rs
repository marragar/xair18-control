//! Puertos: contratos que la capa de infraestructura debe implementar.
//!
//! Se usa "return position impl Trait in traits" (Rust 1.75+) con `+ Send`
//! explicito en lugar de `async fn` para que los futures sean `Send` (lo
//! exige un runtime multihilo como el de Tauri) y para evitar el lint
//! `async_fn_in_public_trait`. Los implementadores pueden escribir `async fn`.
//! Consecuencia: los traits no son object-safe; se usan genericos, no `dyn`.

use std::fmt;
use std::future::Future;
use std::net::IpAddr;
use std::time::Duration;

use xair_domain::{
    BusId, ChannelColor, ChannelId, ChannelName, EffectType, Fader, FxId, FxParam, Gain,
    InsertSlot, MeterBlock, MeterFrame, MixerInfo, Mute, Output, Pan, Param, ParamValue,
    RecallScope, Route, SendTap, Setting, SnapshotId, SnapshotName,
};

/// Error de un adaptador. Sin tipos de librerias externas para no filtrar
/// detalles de infraestructura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortError {
    /// No hubo respuesta a tiempo (o no hay eventos pendientes en el fake).
    Timeout,
    /// No hay conexion con el mezclador.
    NotConnected,
    /// Error de red / sistema operativo.
    Transport(String),
    /// Respuesta inesperada o mal formada.
    Protocol(String),
}

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Timeout => write!(f, "timed out waiting for the mixer"),
            Self::NotConnected => write!(f, "not connected to the mixer"),
            Self::Transport(e) => write!(f, "transport error: {e}"),
            Self::Protocol(e) => write!(f, "protocol error: {e}"),
        }
    }
}

impl std::error::Error for PortError {}

/// Cambio de estado notificado por el mezclador (p. ej. otro cliente movio
/// un fader). Requiere una suscripcion activa (ver [`MixerPort::keepalive`]).
#[derive(Debug, Clone, PartialEq)]
pub enum MixerEvent {
    FaderChanged {
        channel: ChannelId,
        fader: Fader,
    },
    MuteChanged {
        channel: ChannelId,
        mute: Mute,
    },
    NameChanged {
        channel: ChannelId,
        name: ChannelName,
    },
    ColorChanged {
        channel: ChannelId,
        color: ChannelColor,
    },
    PanChanged {
        channel: ChannelId,
        pan: Pan,
    },
    SoloChanged {
        channel: ChannelId,
        on: bool,
    },
    /// Se enlaza o desenlaza una pareja de entradas o de buses. `channel` es el
    /// impar.
    StereoLinkChanged {
        channel: ChannelId,
        linked: bool,
    },
    /// Ha cambiado lo que sale por una salida.
    RouteChanged {
        route: Route,
    },
    GainChanged {
        channel: ChannelId,
        gain: Gain,
    },
    PhantomChanged {
        channel: ChannelId,
        on: bool,
    },
    SendLevelChanged {
        channel: ChannelId,
        bus: BusId,
        level: Fader,
    },
    SendTapChanged {
        channel: ChannelId,
        bus: BusId,
        tap: SendTap,
    },
    ParamChanged {
        channel: ChannelId,
        setting: Setting,
    },
    /// Se ha cargado o guardado una escena.
    SnapshotChanged {
        id: SnapshotId,
    },
    SnapshotRenamed {
        id: SnapshotId,
        name: SnapshotName,
    },
    FxSendLevelChanged {
        channel: ChannelId,
        fx: FxId,
        level: Fader,
    },
    FxSendTapChanged {
        channel: ChannelId,
        fx: FxId,
        tap: SendTap,
    },
    FxTypeChanged {
        fx: FxId,
        effect: EffectType,
    },
    FxParamChanged {
        fx: FxId,
        param: FxParam,
        value: ParamValue,
    },
    InsertSlotChanged {
        channel: ChannelId,
        slot: InsertSlot,
    },
    InsertOnChanged {
        channel: ChannelId,
        on: bool,
    },
}

/// Control de un mezclador concreto ya localizado.
pub trait MixerPort: Send + Sync {
    fn set_fader(
        &self,
        channel: ChannelId,
        fader: Fader,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_fader(
        &self,
        channel: ChannelId,
    ) -> impl Future<Output = Result<Fader, PortError>> + Send;

    fn set_mute(
        &self,
        channel: ChannelId,
        mute: Mute,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_mute(&self, channel: ChannelId) -> impl Future<Output = Result<Mute, PortError>> + Send;

    fn set_name(
        &self,
        channel: ChannelId,
        name: ChannelName,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_name(
        &self,
        channel: ChannelId,
    ) -> impl Future<Output = Result<ChannelName, PortError>> + Send;

    fn set_color(
        &self,
        channel: ChannelId,
        color: ChannelColor,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_color(
        &self,
        channel: ChannelId,
    ) -> impl Future<Output = Result<ChannelColor, PortError>> + Send;

    fn set_pan(
        &self,
        channel: ChannelId,
        pan: Pan,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_pan(&self, channel: ChannelId) -> impl Future<Output = Result<Pan, PortError>> + Send;

    fn set_solo(
        &self,
        channel: ChannelId,
        on: bool,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_solo(&self, channel: ChannelId) -> impl Future<Output = Result<bool, PortError>> + Send;

    /// Quita todos los solos de la mesa, tambien los de tiras que la app no
    /// muestra.
    fn clear_solos(&self) -> impl Future<Output = Result<(), PortError>> + Send;

    /// Pone en una salida la senal que dice `route`.
    fn set_route(&self, route: Route) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_route(&self, output: Output) -> impl Future<Output = Result<Route, PortError>> + Send;

    /// Enlaza o suelta la pareja estereo de `channel`.
    fn set_stereo_link(
        &self,
        channel: ChannelId,
        linked: bool,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    /// Si la tira `channel` esta enlazada con su pareja.
    fn get_stereo_link(
        &self,
        channel: ChannelId,
    ) -> impl Future<Output = Result<bool, PortError>> + Send;

    /// Fuente de la entrada `channel` segun el routing de la mesa, contando
    /// desde 0.
    fn get_input_source(
        &self,
        channel: ChannelId,
    ) -> impl Future<Output = Result<u8, PortError>> + Send;

    /// `channel` es una entrada; se toca el previo de su mismo numero.
    fn set_gain(
        &self,
        channel: ChannelId,
        gain: Gain,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_gain(&self, channel: ChannelId) -> impl Future<Output = Result<Gain, PortError>> + Send;

    /// Alimentacion de 48 V del previo de `channel`.
    fn set_phantom(
        &self,
        channel: ChannelId,
        on: bool,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_phantom(
        &self,
        channel: ChannelId,
    ) -> impl Future<Output = Result<bool, PortError>> + Send;

    /// Cuanto manda `channel` al bus `bus`.
    fn set_send_level(
        &self,
        channel: ChannelId,
        bus: BusId,
        level: Fader,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_send_level(
        &self,
        channel: ChannelId,
        bus: BusId,
    ) -> impl Future<Output = Result<Fader, PortError>> + Send;

    /// Paneo del envio a una pareja de buses enlazados, en su bus impar (spec 066).
    fn set_send_pan(
        &self,
        channel: ChannelId,
        bus: BusId,
        pan: Pan,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_send_pan(
        &self,
        channel: ChannelId,
        bus: BusId,
    ) -> impl Future<Output = Result<Pan, PortError>> + Send;

    fn set_send_tap(
        &self,
        channel: ChannelId,
        bus: BusId,
        tap: SendTap,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_send_tap(
        &self,
        channel: ChannelId,
        bus: BusId,
    ) -> impl Future<Output = Result<SendTap, PortError>> + Send;

    /// Parametro de procesado de una tira. Los que tiene cada tira los dice
    /// [`Param::in_block`].
    fn set_param(
        &self,
        channel: ChannelId,
        setting: Setting,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_param(
        &self,
        channel: ChannelId,
        param: Param,
    ) -> impl Future<Output = Result<Setting, PortError>> + Send;

    /// Nombre de un hueco de escena; vacio si no se ha usado.
    fn get_snapshot_name(
        &self,
        id: SnapshotId,
    ) -> impl Future<Output = Result<SnapshotName, PortError>> + Send;

    /// La ultima escena cargada o guardada. `None` si no hay ninguna.
    fn get_current_snapshot(
        &self,
    ) -> impl Future<Output = Result<Option<SnapshotId>, PortError>> + Send;

    /// Que recupera la escena al cargarla. `None` si la mesa contesta algo que
    /// no es un alcance.
    fn get_recall_scope(
        &self,
        id: SnapshotId,
    ) -> impl Future<Output = Result<Option<RecallScope>, PortError>> + Send;

    /// Cambia el alcance al momento, sin guardar la escena.
    fn set_recall_scope(
        &self,
        id: SnapshotId,
        scope: RecallScope,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    /// Cambia el estado entero de la mesa.
    fn load_snapshot(&self, id: SnapshotId) -> impl Future<Output = Result<(), PortError>> + Send;

    /// Guarda el estado actual, sustituyendo lo que hubiera.
    fn save_snapshot(
        &self,
        id: SnapshotId,
        name: SnapshotName,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    /// Cambia el nombre sin tocar lo guardado.
    fn rename_snapshot(
        &self,
        id: SnapshotId,
        name: SnapshotName,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn delete_snapshot(&self, id: SnapshotId)
        -> impl Future<Output = Result<(), PortError>> + Send;

    /// Cuanto manda `channel` al efecto `fx`.
    fn set_fx_send_level(
        &self,
        channel: ChannelId,
        fx: FxId,
        level: Fader,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_fx_send_level(
        &self,
        channel: ChannelId,
        fx: FxId,
    ) -> impl Future<Output = Result<Fader, PortError>> + Send;

    fn set_fx_send_tap(
        &self,
        channel: ChannelId,
        fx: FxId,
        tap: SendTap,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_fx_send_tap(
        &self,
        channel: ChannelId,
        fx: FxId,
    ) -> impl Future<Output = Result<SendTap, PortError>> + Send;

    /// Que algoritmo tiene cargado el procesador `fx`.
    fn set_effect_type(
        &self,
        fx: FxId,
        effect: EffectType,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_effect_type(
        &self,
        fx: FxId,
    ) -> impl Future<Output = Result<EffectType, PortError>> + Send;

    /// Un parametro del algoritmo cargado en `fx`.
    fn set_effect_param(
        &self,
        fx: FxId,
        param: FxParam,
        value: ParamValue,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_effect_param(
        &self,
        fx: FxId,
        param: FxParam,
    ) -> impl Future<Output = Result<ParamValue, PortError>> + Send;

    /// Que hueco de efecto tiene insertado la tira.
    fn set_insert_slot(
        &self,
        channel: ChannelId,
        slot: InsertSlot,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_insert_slot(
        &self,
        channel: ChannelId,
    ) -> impl Future<Output = Result<InsertSlot, PortError>> + Send;

    /// Si la senal pasa por el insert.
    fn set_insert_on(
        &self,
        channel: ChannelId,
        on: bool,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    fn get_insert_on(
        &self,
        channel: ChannelId,
    ) -> impl Future<Output = Result<bool, PortError>> + Send;

    /// Crea o renueva la suscripcion a cambios. Debe llamarse periodicamente
    /// (el X Air la caduca a los ~10 s). La periodicidad es responsabilidad
    /// de infraestructura.
    fn keepalive(&self) -> impl Future<Output = Result<(), PortError>> + Send;

    /// Espera el siguiente cambio notificado por el mezclador.
    fn next_event(&self) -> impl Future<Output = Result<MixerEvent, PortError>> + Send;

    /// Bloques de medidores que se quieren recibir; sustituye a los anteriores.
    /// Mantener viva la peticion es responsabilidad de infraestructura.
    fn watch_meters(
        &self,
        blocks: Vec<MeterBlock>,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    /// Que tira analiza el espectro ([`MeterBlock::Rta`]). La mesa analiza una
    /// sola senal a la vez.
    fn set_analyzer(
        &self,
        channel: ChannelId,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    /// Espera la siguiente lectura de un bloque pedido. Si se consumen despacio
    /// se pierden las mas antiguas.
    fn next_meters(&self) -> impl Future<Output = Result<MeterFrame, PortError>> + Send;
}

/// Descubrimiento de mezcladores en la red local.
pub trait DiscoveryPort: Send + Sync {
    /// Busca mezcladores durante `timeout` y devuelve los que respondan.
    fn discover(
        &self,
        timeout: Duration,
    ) -> impl Future<Output = Result<Vec<MixerInfo>, PortError>> + Send;

    /// Pregunta a una IP concreta si hay un mezclador (spec 052). `None` si no
    /// responde dentro de `timeout`.
    fn probe(
        &self,
        ip: IpAddr,
        timeout: Duration,
    ) -> impl Future<Output = Result<Option<MixerInfo>, PortError>> + Send;
}
