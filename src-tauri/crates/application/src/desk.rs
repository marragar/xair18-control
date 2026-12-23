//! Leer la mesa entera y dejarla como estaba (specs 046 y 085).

use std::collections::HashMap;
use std::sync::Arc;

use xair_domain::{Change, ChannelId, Control, ControlValue, Desk};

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
}

impl From<Control> for Family {
    fn from(control: Control) -> Self {
        match control {
            Control::SendLevel(_) | Control::SendTap(_) => Self::Sends,
            Control::Param(_) => Self::Params,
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
        let mixer = self.mixer.as_ref();
        let mut desk = Desk::default();
        let mut missing = 0;
        let mut silent: HashMap<(bool, Family), usize> = HashMap::new();
        for channel in ChannelId::strips() {
            let input = channel.is_input();
            let preamp = uses_own_preamp(mixer, channel).await?;
            for control in Control::all(channel) {
                if matches!(control, Control::Gain | Control::Phantom) && !preamp {
                    continue;
                }
                let failures = silent.entry((input, control.into())).or_default();
                let essential = input && matches!(control, Control::Fader | Control::Mute);
                if *failures >= Self::MAX_MISSING && !essential {
                    missing += 1;
                    continue;
                }
                match read(mixer, channel, control).await {
                    Ok(value) => {
                        *failures = 0;
                        desk.push(channel, value);
                    }
                    Err(PortError::Timeout) if !essential => {
                        *failures += 1;
                        missing += 1;
                    }
                    Err(e) => return Err(e.into()),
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
        let now = ReadDesk::new(Arc::clone(&self.mixer)).execute().await?;
        let (changes, unknown) = target.changes_from(&now.desk);
        let mut applied = self.write(changes).await?;
        applied.failed += unknown;
        Ok(applied)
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
                    Ok(_) | Err(PortError::Timeout) => left.push(change),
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
    })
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
    }
}
