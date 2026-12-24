//! Spec 064: detector de acoples. Escucha una senal con el analizador de la mesa
//! y corta en el ecualizador que este actuando.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xair_domain::{
    ChannelId, ChannelKind, EqBand, FeedbackDetector, GeqBand, Howl, MeterBlock, MeterFrame,
    MeterPoint, Param, ParamBlock, Setting,
};

use crate::{AppError, MixerPort};

/// Tramas que se tiran al cambiar de senal: aun pueden ser de la anterior.
const SETTLING: u8 = 6;
/// Lo que se quita cada vez.
const STEP_DB: f32 = 3.0;
/// Tipos de banda del parametrico.
const LOW_CUT: u8 = 0;
const BELL: u8 = 2;
const VINTAGE: u8 = 3;
const HIGH_CUT: u8 = 5;
/// Una banda esta "en la frecuencia" si no se separa mas de un sexto de octava.
const NEAR_OCTAVES: f32 = 1.0 / 6.0;
/// Por debajo de esto una banda no hace nada.
const FLAT_DB: f32 = 0.2;
/// El Q mas estrecho.
const NARROW_Q: f32 = 10.0;

#[derive(Debug)]
struct Watching {
    channel: ChannelId,
    detector: FeedbackDetector,
    settling: u8,
}

/// Que se esta escuchando y los acoples que se oyen.
#[derive(Debug)]
pub struct FeedbackWatch<M> {
    mixer: Arc<M>,
    watching: Mutex<Option<Watching>>,
}

impl<M: MixerPort> FeedbackWatch<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self {
            mixer,
            watching: Mutex::new(None),
        }
    }

    fn watching(&self) -> MutexGuard<'_, Option<Watching>> {
        self.watching.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `None` deja de escuchar.
    pub async fn listen(&self, channel: Option<ChannelId>) -> Result<(), AppError> {
        *self.watching() = None;
        if let Some(channel) = channel {
            self.mixer.set_analyzer(channel).await?;
            *self.watching() = Some(Watching {
                channel,
                detector: FeedbackDetector::default(),
                settling: SETTLING,
            });
        }
        Ok(())
    }

    /// Los acoples que suenan, si la trama es del analizador y se esta escuchando.
    pub fn hear(&self, frame: &MeterFrame) -> Option<(ChannelId, Vec<Howl>)> {
        if frame.block != MeterBlock::Rta {
            return None;
        }
        let levels: Vec<f32> = frame
            .readings
            .iter()
            .find(|r| r.point == MeterPoint::Spectrum)?
            .levels
            .iter()
            .map(|l| l.db())
            .collect();
        let mut watching = self.watching();
        let watching = watching.as_mut()?;
        if watching.settling > 0 {
            watching.settling -= 1;
            return None;
        }
        Some((watching.channel, watching.detector.push(&levels)))
    }
}

/// Una banda bajada.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    pub channel: ChannelId,
    /// La ganancia que se ha bajado.
    pub gain: Param,
    /// La frecuencia en la que actua.
    pub hz: f32,
    pub before_db: f32,
    pub after_db: f32,
}

/// Por que no se ha cortado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// La banda ya esta en el tope.
    AtLimit,
    /// Todas las bandas del parametrico estan en uso.
    NoFreeBand,
    /// El ecualizador esta quitado y al ponerlo sonaria distinto.
    EqOff,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CutOutcome {
    Done(Cut),
    Refused(Refusal),
}

#[derive(Debug, Clone, Copy)]
struct Band {
    band: EqBand,
    kind: u8,
    hz: f32,
    db: f32,
}

impl Band {
    /// Sin efecto en el sonido: se puede usar.
    fn is_free(&self) -> bool {
        self.db.abs() < FLAT_DB && self.kind != LOW_CUT && self.kind != HIGH_CUT
    }
}

#[derive(Debug)]
pub struct FeedbackCut<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> FeedbackCut<M> {
    /// `mixer` debe avisar a la ventana: hay cortes que hace la app sola.
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Deja una banda como estaba antes de un corte.
    pub async fn restore(&self, channel: ChannelId, setting: Setting) -> Result<(), AppError> {
        if !matches!(setting.param(), Param::EqGain(_) | Param::GeqGain(_))
            || !Param::all(channel).contains(&setting.param())
        {
            return Err(AppError::InvalidInput(
                "this is not an EQ gain of the strip",
            ));
        }
        self.mixer.set_param(channel, setting).await?;
        Ok(())
    }

    async fn value(&self, channel: ChannelId, param: Param) -> Result<f32, AppError> {
        Ok(self.mixer.get_param(channel, param).await?.value())
    }

    async fn write(&self, channel: ChannelId, param: Param, value: f32) -> Result<f32, AppError> {
        let setting = Setting::new(param, value)?;
        self.mixer.set_param(channel, setting).await?;
        Ok(setting.value())
    }

    /// Quita 3 dB en `hz`, sin bajar ninguna banda de `-max_db`. En los buses y el
    /// LR con el grafico puesto se corta en el grafico; si no, en el parametrico.
    pub async fn execute(
        &self,
        channel: ChannelId,
        hz: f32,
        max_db: f32,
    ) -> Result<CutOutcome, AppError> {
        if !(20.0..=20_000.0).contains(&hz) || !(0.0..=15.0).contains(&max_db) {
            return Err(AppError::InvalidInput("cut out of range"));
        }
        if !Param::all(channel).contains(&Param::EqOn) {
            return Err(AppError::InvalidInput("this strip has no EQ"));
        }
        let has_geq = matches!(channel.kind(), ChannelKind::Bus(_) | ChannelKind::Main);
        if has_geq && self.value(channel, Param::EqMode).await? >= 1.0 {
            self.cut_graphic(channel, hz, max_db).await
        } else {
            self.cut_parametric(channel, hz, max_db).await
        }
    }

    async fn cut_graphic(
        &self,
        channel: ChannelId,
        hz: f32,
        max_db: f32,
    ) -> Result<CutOutcome, AppError> {
        let band = GeqBand::nearest(hz);
        let gain = Param::GeqGain(band);
        let before = self.value(channel, gain).await?;
        let after = (before - STEP_DB).max(-max_db);
        if after >= before {
            return Ok(CutOutcome::Refused(Refusal::AtLimit));
        }
        let off = self.value(channel, Param::EqOn).await? < 0.5;
        if off {
            for other in Param::in_block(channel, ParamBlock::Geq) {
                if self.value(channel, other).await?.abs() >= FLAT_DB {
                    return Ok(CutOutcome::Refused(Refusal::EqOff));
                }
            }
        }
        let after = self.write(channel, gain, after).await?;
        if off {
            self.write(channel, Param::EqOn, 1.0).await?;
        }
        Ok(CutOutcome::Done(Cut {
            channel,
            gain,
            // La banda del grafico, no la que se ha oido.
            hz: 20.0 * 2_f32.powf(f32::from(band.number() - 1) / 3.0),
            before_db: before,
            after_db: after,
        }))
    }

    async fn bands(&self, channel: ChannelId) -> Result<Vec<Band>, AppError> {
        let mut bands = Vec::new();
        for param in Param::in_block(channel, ParamBlock::Eq) {
            if let Param::EqType(band) = param {
                bands.push(Band {
                    band,
                    kind: self.value(channel, param).await?.round() as u8,
                    hz: self.value(channel, Param::EqFrequency(band)).await?,
                    db: self.value(channel, Param::EqGain(band)).await?,
                });
            }
        }
        Ok(bands)
    }

    async fn cut_parametric(
        &self,
        channel: ChannelId,
        hz: f32,
        max_db: f32,
    ) -> Result<CutOutcome, AppError> {
        let bands = self.bands(channel).await?;
        let distance = |b: &Band| (b.hz / hz).log2().abs();
        let near = bands
            .iter()
            .filter(|b| (b.kind == BELL || b.kind == VINTAGE) && !b.is_free())
            .filter(|b| distance(b) <= NEAR_OCTAVES)
            .min_by(|a, b| distance(a).total_cmp(&distance(b)));
        let Some(band) = near.or_else(|| bands.iter().find(|b| b.is_free())) else {
            return Ok(CutOutcome::Refused(Refusal::NoFreeBand));
        };
        let after = (band.db - STEP_DB).max(-max_db);
        if after >= band.db {
            return Ok(CutOutcome::Refused(Refusal::AtLimit));
        }
        let off = self.value(channel, Param::EqOn).await? < 0.5;
        if off && !bands.iter().all(Band::is_free) {
            return Ok(CutOutcome::Refused(Refusal::EqOff));
        }
        let at = if near.is_some() {
            band.hz
        } else {
            // La banda no hacia nada: se prepara antes de bajarla.
            self.write(channel, Param::EqType(band.band), f32::from(BELL))
                .await?;
            self.write(channel, Param::EqQ(band.band), NARROW_Q).await?;
            self.write(channel, Param::EqFrequency(band.band), hz)
                .await?
        };
        let gain = Param::EqGain(band.band);
        let after_db = self.write(channel, gain, after).await?;
        if off {
            self.write(channel, Param::EqOn, 1.0).await?;
        }
        Ok(CutOutcome::Done(Cut {
            channel,
            gain,
            hz: at,
            before_db: band.db,
            after_db,
        }))
    }
}
