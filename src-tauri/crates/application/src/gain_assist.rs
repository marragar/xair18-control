//! Spec 059: al cambiar la ganancia, mover lo que depende de ella (umbrales de
//! gate y compresor, fader y envios antes del fader) para que la mezcla suene
//! igual.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xair_domain::{BusId, ChannelId, Fader, FxId, Gain, Param, Setting, BUSES};

use crate::use_cases::require_own_preamp;
use crate::{AppError, MixerPort};

/// Margen para reconocer un nivel escrito por aqui: un paso de envio de la mesa.
const SAME_LEVEL: f32 = 0.0065;
/// Y un umbral: medio dB, que es su paso.
const SAME_DB: f32 = 0.26;
/// dB maximos de un fader o un envio.
const TOP_DB: f32 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Target {
    Fader,
    Send(BusId),
    FxSend(FxId),
    Threshold(Param),
}

/// Lo que de verdad se queria poner. La mesa redondea y recorta: sin guardarlo,
/// subir y bajar la ganancia no dejaria la mezcla como estaba.
#[derive(Debug, Clone, Copy)]
struct Kept {
    db: f32,
    /// Lo escrito (posicion de fader, o dB en un umbral). Si ya no esta, alguien
    /// lo ha tocado y `db` no vale.
    written: f32,
}

#[derive(Debug, Clone, Copy)]
enum Value {
    Level(Fader),
    Threshold(Setting),
}

#[derive(Debug, Clone, Copy)]
struct Change {
    target: Target,
    value: Value,
    kept: Kept,
    /// Si ya esta puesto y no hace falta escribirlo.
    same: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Assisted {
    pub gain: Gain,
    /// Algo no ha cabido en su recorrido y la mezcla no suena del todo igual.
    pub short: bool,
}

#[derive(Debug)]
pub struct AssistedGain<M> {
    /// Por donde se escribe la ganancia.
    mixer: Arc<M>,
    /// Por donde se escribe lo que se compensa: quien mueve la ganancia tambien
    /// tiene que enterarse.
    follow: Arc<M>,
    kept: Mutex<HashMap<(ChannelId, Target), Kept>>,
}

impl<M: MixerPort> AssistedGain<M> {
    pub fn new(mixer: Arc<M>, follow: Arc<M>) -> Self {
        Self {
            mixer,
            follow,
            kept: Mutex::default(),
        }
    }

    fn kept(&self) -> MutexGuard<'_, HashMap<(ChannelId, Target), Kept>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Cambia la ganancia y compensa. Se lee todo antes de escribir nada.
    pub async fn execute(&self, channel: ChannelId, db: f32) -> Result<Assisted, AppError> {
        let gain = Gain::from_db(db)?;
        require_own_preamp(self.mixer.as_ref(), channel).await?;
        let delta = gain.db() - self.mixer.get_gain(channel).await?.db();
        // Con la entrada en USB el previo no llega a la tira.
        let usb = self
            .mixer
            .get_param(channel, Param::UsbInput)
            .await?
            .value()
            > 0.0;
        if delta == 0.0 || usb {
            self.mixer.set_gain(channel, gain).await?;
            return Ok(Assisted { gain, short: false });
        }
        let (changes, short) = self.plan(channel, delta).await?;
        // Primero lo que baja el volumen, para que no haya un golpe en medio.
        if delta > 0.0 {
            self.apply(channel, &changes).await?;
            self.mixer.set_gain(channel, gain).await?;
        } else {
            self.mixer.set_gain(channel, gain).await?;
            self.apply(channel, &changes).await?;
        }
        Ok(Assisted { gain, short })
    }

    async fn plan(&self, channel: ChannelId, delta: f32) -> Result<(Vec<Change>, bool), AppError> {
        let mixer = self.mixer.as_ref();
        let mut changes = Vec::new();
        let mut short = false;

        for (threshold, key) in [
            (Param::GateThreshold, Param::GateKeySource),
            (Param::CompThreshold, Param::CompKeySource),
        ] {
            // Si escucha a otra tira, el umbral es de la senal de esa otra.
            if mixer.get_param(channel, key).await?.value() != 0.0 {
                continue;
            }
            let current = mixer.get_param(channel, threshold).await?.value();
            let target = Target::Threshold(threshold);
            let before = self
                .kept()
                .get(&(channel, target))
                .filter(|k| (k.written - current).abs() <= SAME_DB)
                .map_or(current, |k| k.db);
            let wanted = before + delta;
            let scale = threshold.scale();
            short |= !(scale.min()..=scale.max()).contains(&wanted);
            let setting = Setting::new(threshold, wanted.clamp(scale.min(), scale.max()))?;
            changes.push(Change {
                target,
                value: Value::Threshold(setting),
                kept: Kept {
                    db: wanted,
                    written: setting.value(),
                },
                same: setting.value() == current,
            });
        }

        let mut levels = vec![(Target::Fader, mixer.get_fader(channel).await?)];
        // Los envios despues del fader ya van compensados con el fader.
        for number in 1..=BUSES {
            let bus = BusId::new(number)?;
            if mixer.get_send_tap(channel, bus).await?.before_fader() {
                let level = mixer.get_send_level(channel, bus).await?;
                levels.push((Target::Send(bus), level));
            }
        }
        if channel.has_fx_sends() {
            for fx in FxId::all() {
                if mixer.get_fx_send_tap(channel, fx).await?.before_fader() {
                    let level = mixer.get_fx_send_level(channel, fx).await?;
                    levels.push((Target::FxSend(fx), level));
                }
            }
        }
        for (target, current) in levels {
            let before = self
                .kept()
                .get(&(channel, target))
                .filter(|k| (k.written - current.value()).abs() <= SAME_LEVEL)
                .map(|k| k.db);
            // Lo que esta apagado sigue apagado.
            if before.is_none() && current == Fader::MIN {
                continue;
            }
            let wanted = before.unwrap_or_else(|| current.to_db()) - delta;
            short |= wanted > TOP_DB;
            let level = Fader::from_db(wanted)?;
            changes.push(Change {
                target,
                value: Value::Level(level),
                kept: Kept {
                    db: wanted,
                    written: level.value(),
                },
                same: level == current,
            });
        }
        Ok((changes, short))
    }

    async fn apply(&self, channel: ChannelId, changes: &[Change]) -> Result<(), AppError> {
        let port = self.follow.as_ref();
        for change in changes {
            if !change.same {
                match (change.target, change.value) {
                    (_, Value::Threshold(setting)) => port.set_param(channel, setting).await?,
                    (Target::Fader, Value::Level(level)) => port.set_fader(channel, level).await?,
                    (Target::Send(bus), Value::Level(level)) => {
                        port.set_send_level(channel, bus, level).await?;
                    }
                    (Target::FxSend(fx), Value::Level(level)) => {
                        port.set_fx_send_level(channel, fx, level).await?;
                    }
                    (Target::Threshold(_), Value::Level(_)) => {}
                }
            }
            self.kept().insert((channel, change.target), change.kept);
        }
        Ok(())
    }
}
