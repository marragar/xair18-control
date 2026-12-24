//! Leer la mesa entera y dejarla como estaba (specs 046 y 085).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xair_domain::{Change, ChannelId, Control, ControlValue, Desk, DeskGroup, FxId};

use crate::use_cases::uses_own_preamp;
use crate::{AppError, MixerPort, PortError};

/// Lo leido, y cuantos valores no ha contestado la mesa.
#[derive(Debug, Clone, PartialEq)]
pub struct DeskReading {
    pub desk: Desk,
    pub missing: usize,
}

/// Spec: `specs/046-escenas-archivo` (RF-2).
#[derive(Debug)]
pub struct ReadDesk<M> {
    mixer: Arc<M>,
}

/// Controles cuya direccion se parece: si varios seguidos no contestan, lo
/// normal es que no conteste ninguno.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Family {
    Basic,
    Sends,
    Params,
    FxSends,
    Inserts,
    Links,
    Effects,
    Routes,
}

impl From<Control> for Family {
    fn from(control: Control) -> Self {
        match control {
            Control::SendLevel(_) | Control::SendTap(_) | Control::SendPan(_) => Self::Sends,
            Control::Param(_) => Self::Params,
            Control::FxSendLevel(_) | Control::FxSendTap(_) => Self::FxSends,
            Control::InsertSlot | Control::InsertOn => Self::Inserts,
            Control::Link => Self::Links,
            Control::Effect | Control::EffectParam(_) => Self::Effects,
            Control::Route(_) => Self::Routes,
            _ => Self::Basic,
        }
    }
}

impl<M: MixerPort> ReadDesk<M> {
    /// Faltas seguidas tras las que se deja de preguntar por una familia: cada
    /// una cuesta mas de un segundo.
    const MAX_MISSING: usize = 4;

    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Las entradas tienen que contestar al fader y al mute; lo demas, si falta,
    /// se cuenta y se sigue.
    pub async fn execute(&self) -> Result<DeskReading, AppError> {
        self.strips(ChannelId::strips().collect()).await
    }

    /// Solo esas tiras. Lo basico de todas va antes que envios y procesado: es
    /// lo que mas se mueve mientras se lee.
    pub async fn strips(&self, channels: Vec<ChannelId>) -> Result<DeskReading, AppError> {
        let mixer = self.mixer.as_ref();
        let mut desk = Desk::default();
        let mut missing = 0;
        let mut silent: HashMap<(bool, Family), usize> = HashMap::new();
        for basic in [true, false] {
            for &channel in &channels {
                let input = channel.is_input();
                let preamp = basic && uses_own_preamp(mixer, channel).await?;
                // Los que tiene el algoritmo cargado; sin saber cual, ninguno.
                let mut effect_params = 0;
                for control in Control::all(channel) {
                    let family = Family::from(control);
                    if (family == Family::Basic) != basic {
                        continue;
                    }
                    if matches!(control, Control::EffectParam(p) if p.number() > effect_params) {
                        continue;
                    }
                    if matches!(control, Control::Gain | Control::Phantom) && !preamp {
                        continue;
                    }
                    let failures = silent.entry((input, family)).or_default();
                    let essential = input && matches!(control, Control::Fader | Control::Mute);
                    if *failures >= Self::MAX_MISSING && !essential {
                        missing += 1;
                        continue;
                    }
                    match read(mixer, channel, control).await {
                        Ok(value) => {
                            *failures = 0;
                            if let ControlValue::Effect(effect) = value {
                                effect_params = effect.param_count();
                            }
                            desk.push(channel, value);
                        }
                        Err(PortError::Protocol(_)) if control.is_extra() => {
                            *failures += 1;
                            missing += 1;
                        }
                        Err(PortError::Timeout) if !essential => {
                            *failures += 1;
                            missing += 1;
                        }
                        Err(e) => return Err(e.into()),
                    }
                }
            }
        }
        Ok(DeskReading { desk, missing })
    }
}

/// Que ha pasado al escribir.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Applied {
    pub changed: usize,
    /// Los que la mesa no ha aceptado o no se han podido comparar.
    pub failed: usize,
}

/// Spec: `specs/046-escenas-archivo` (RF-6 y RF-7).
#[derive(Debug)]
pub struct ApplyDesk<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> ApplyDesk<M> {
    /// Veces que se escribe un valor antes de darlo por perdido.
    const ATTEMPTS: usize = 3;

    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Deja la mesa como `target`. Lo que `target` no tiene no se toca.
    pub async fn execute(&self, target: &Desk) -> Result<Applied, AppError> {
        let channels = ChannelId::strips().collect();
        let (mut applied, unknown) = self.bring(target, channels, |_| true).await?;
        applied.failed += unknown;
        Ok(applied)
    }

    /// Lee `channels` y escribe lo que difiera de `target` y admita `wanted`.
    /// Devuelve tambien cuantos valores no se han podido comparar.
    async fn bring(
        &self,
        target: &Desk,
        channels: Vec<ChannelId>,
        wanted: impl Fn(&Change) -> bool,
    ) -> Result<(Applied, usize), AppError> {
        let reader = ReadDesk::new(Arc::clone(&self.mixer));
        let now = reader.strips(channels.clone()).await?;
        let (mut changes, unknown) = target.changes_from(&now.desk);
        changes.retain(&wanted);
        if !changes.iter().any(Change::is_link) {
            return Ok((self.write(changes).await?, unknown));
        }
        // Al enlazar, la mesa copia ajustes de una tira a la otra: primero se
        // baja lo que haya que bajar y se enlaza, y despues se vuelve a mirar.
        changes.retain(|c| c.stage() <= 1 || c.is_link());
        // Las que reciben la copia tambien hay que reponerlas, aunque no se
        // hayan pedido.
        let partners: Vec<_> = changes
            .iter()
            .filter(|c| c.to == ControlValue::Link(true))
            .filter_map(|c| c.channel.stereo_pair().map(|(_, even)| even))
            .collect();
        let first = self.write(changes).await?;
        let mut channels = channels;
        channels.extend(&partners);
        channels.sort();
        channels.dedup();
        let now = reader.strips(channels).await?;
        let mut changes = target.changes_from(&now.desk).0;
        // Sin encender unos 48 V que no se han pedido.
        changes.retain(|c| {
            wanted(c) || partners.contains(&c.channel) && c.to != ControlValue::Phantom(true)
        });
        let mut applied = self.write(changes).await?;
        applied.changed += first.changed;
        Ok((applied, unknown))
    }

    /// Escribe los cambios de lo que baja a lo que sube, relee y repite lo que
    /// no haya llegado.
    pub async fn write(&self, mut changes: Vec<Change>) -> Result<Applied, AppError> {
        let mixer = self.mixer.as_ref();
        let total = changes.len();
        changes.sort_by_key(Change::stage);
        for _ in 0..Self::ATTEMPTS {
            for change in &changes {
                write(mixer, change.channel, &change.to).await?;
            }
            let mut left = Vec::new();
            for change in changes {
                match read(mixer, change.channel, change.to.control()).await {
                    Ok(value) if value.close_to(&change.to) => {}
                    Ok(_) | Err(PortError::Timeout | PortError::Protocol(_)) => left.push(change),
                    Err(e) => return Err(e.into()),
                }
            }
            changes = left;
            if changes.is_empty() {
                break;
            }
        }
        Ok(Applied {
            changed: total - changes.len(),
            failed: changes.len(),
        })
    }
}

#[derive(Debug, Default)]
struct Reference {
    /// Sube con cada peticion de recordar: solo vale la ultima.
    turn: u64,
    desk: Option<Arc<Desk>>,
}

/// Spec: `specs/085-diferencias`. Recuerda como estaba la mesa y dice que ha
/// cambiado.
#[derive(Debug)]
pub struct CompareDesk<M> {
    mixer: Arc<M>,
    reference: Mutex<Reference>,
}

impl<M: MixerPort> CompareDesk<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self {
            mixer,
            reference: Mutex::default(),
        }
    }

    /// Lee la mesa y la toma como referencia. La anterior deja de valer desde
    /// ahora mismo. Devuelve los valores sin respuesta.
    pub async fn remember(&self) -> Result<usize, AppError> {
        let turn = {
            let mut reference = self.lock();
            reference.turn += 1;
            reference.desk = None;
            reference.turn
        };
        let reading = ReadDesk::new(Arc::clone(&self.mixer)).execute().await?;
        let mut reference = self.lock();
        if reference.turn == turn {
            reference.desk = Some(Arc::new(reading.desk));
        }
        Ok(reading.missing)
    }

    /// Lo que habria que cambiar para volver a la referencia.
    pub async fn differences(&self) -> Result<Vec<Change>, AppError> {
        self.changes(ChannelId::strips().collect()).await
    }

    /// Deja esas tiras, o las salidas, como en la referencia.
    pub async fn restore(&self, groups: Vec<DeskGroup>) -> Result<Applied, AppError> {
        let reference = self.reference()?;
        let mut channels: Vec<_> = groups
            .iter()
            .map(|group| match group {
                DeskGroup::Strip(channel) => *channel,
                DeskGroup::Outputs => ChannelId::main(),
            })
            .collect();
        channels.sort();
        channels.dedup();
        let apply = ApplyDesk::new(Arc::clone(&self.mixer));
        let wanted = |c: &Change| groups.contains(&c.group());
        Ok(apply.bring(&reference, channels, wanted).await?.0)
    }

    fn reference(&self) -> Result<Arc<Desk>, AppError> {
        let reference = self.lock().desk.clone();
        reference.ok_or(AppError::InvalidInput("nothing to compare with"))
    }

    async fn changes(&self, channels: Vec<ChannelId>) -> Result<Vec<Change>, AppError> {
        let reference = self.reference()?;
        let now = ReadDesk::new(Arc::clone(&self.mixer))
            .strips(channels)
            .await?;
        Ok(reference.changes_from(&now.desk).0)
    }

    fn lock(&self) -> MutexGuard<'_, Reference> {
        self.reference
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

async fn read<M: MixerPort>(
    mixer: &M,
    channel: ChannelId,
    control: Control,
) -> Result<ControlValue, PortError> {
    Ok(match control {
        Control::Fader => ControlValue::Fader(mixer.get_fader(channel).await?),
        Control::Mute => ControlValue::Mute(mixer.get_mute(channel).await?),
        Control::Name => ControlValue::Name(mixer.get_name(channel).await?),
        Control::Color => ControlValue::Color(mixer.get_color(channel).await?),
        Control::Pan => ControlValue::Pan(mixer.get_pan(channel).await?),
        Control::Gain => ControlValue::Gain(mixer.get_gain(channel).await?),
        Control::Phantom => ControlValue::Phantom(mixer.get_phantom(channel).await?),
        Control::SendLevel(bus) => {
            ControlValue::SendLevel(bus, mixer.get_send_level(channel, bus).await?)
        }
        Control::SendTap(bus) => {
            ControlValue::SendTap(bus, mixer.get_send_tap(channel, bus).await?)
        }
        Control::Param(param) => ControlValue::Param(mixer.get_param(channel, param).await?),
        Control::SendPan(bus) => {
            ControlValue::SendPan(bus, mixer.get_send_pan(channel, bus).await?)
        }
        Control::FxSendLevel(fx) => {
            ControlValue::FxSendLevel(fx, mixer.get_fx_send_level(channel, fx).await?)
        }
        Control::FxSendTap(fx) => {
            ControlValue::FxSendTap(fx, mixer.get_fx_send_tap(channel, fx).await?)
        }
        Control::InsertSlot => ControlValue::InsertSlot(mixer.get_insert_slot(channel).await?),
        Control::InsertOn => ControlValue::InsertOn(mixer.get_insert_on(channel).await?),
        Control::Link => ControlValue::Link(mixer.get_stereo_link(channel).await?),
        Control::Effect => ControlValue::Effect(mixer.get_effect_type(processor(channel)?).await?),
        Control::EffectParam(param) => {
            let fx = processor(channel)?;
            ControlValue::EffectParam(param, mixer.get_effect_param(fx, param).await?)
        }
        Control::Route(output) => ControlValue::Route(mixer.get_route(output).await?),
    })
}

fn processor(channel: ChannelId) -> Result<FxId, PortError> {
    channel
        .effect()
        .ok_or_else(|| PortError::Protocol("this strip has no effect".to_owned()))
}

async fn write<M: MixerPort>(
    mixer: &M,
    channel: ChannelId,
    value: &ControlValue,
) -> Result<(), PortError> {
    match value {
        ControlValue::Fader(fader) => mixer.set_fader(channel, *fader).await,
        ControlValue::Mute(mute) => mixer.set_mute(channel, *mute).await,
        ControlValue::Name(name) => mixer.set_name(channel, name.clone()).await,
        ControlValue::Color(color) => mixer.set_color(channel, *color).await,
        ControlValue::Pan(pan) => mixer.set_pan(channel, *pan).await,
        ControlValue::Gain(gain) => mixer.set_gain(channel, *gain).await,
        ControlValue::Phantom(on) => mixer.set_phantom(channel, *on).await,
        ControlValue::SendLevel(bus, level) => mixer.set_send_level(channel, *bus, *level).await,
        ControlValue::SendTap(bus, tap) => mixer.set_send_tap(channel, *bus, *tap).await,
        ControlValue::Param(setting) => mixer.set_param(channel, *setting).await,
        ControlValue::SendPan(bus, pan) => mixer.set_send_pan(channel, *bus, *pan).await,
        ControlValue::FxSendLevel(fx, level) => mixer.set_fx_send_level(channel, *fx, *level).await,
        ControlValue::FxSendTap(fx, tap) => mixer.set_fx_send_tap(channel, *fx, *tap).await,
        ControlValue::InsertSlot(slot) => mixer.set_insert_slot(channel, *slot).await,
        ControlValue::InsertOn(on) => mixer.set_insert_on(channel, *on).await,
        ControlValue::Link(linked) => mixer.set_stereo_link(channel, *linked).await,
        ControlValue::Effect(effect) => mixer.set_effect_type(processor(channel)?, *effect).await,
        ControlValue::EffectParam(param, value) => {
            mixer
                .set_effect_param(processor(channel)?, *param, *value)
                .await
        }
        ControlValue::Route(route) => mixer.set_route(*route).await,
    }
}
