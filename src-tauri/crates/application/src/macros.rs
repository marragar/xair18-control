//! Spec 063: macros. Una lista de pasos que se ejecutan en orden y se pueden
//! deshacer.

use std::sync::Arc;

use xair_domain::{BusId, ChannelId, Fader, Mute};

use crate::{AppError, MixerPort, TechnicianMix};

/// A donde se lleva un nivel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Level {
    To(Fader),
    /// Sube o baja tantos dB desde donde este. Lo cerrado sigue cerrado.
    By(f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    Mute {
        channel: ChannelId,
        mute: Mute,
    },
    Fader {
        channel: ChannelId,
        level: Level,
    },
    Send {
        channel: ChannelId,
        bus: BusId,
        level: Level,
    },
}

/// Un paso que ha cambiado algo, en valores absolutos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Done {
    pub before: Step,
    pub after: Step,
}

/// Lo que ha hecho una macro. Si falla un paso no se sigue, pero lo hecho hay
/// que poder deshacerlo.
#[derive(Debug)]
pub struct Ran {
    pub done: Vec<Done>,
    pub failed: Option<AppError>,
}

fn resolve(current: Fader, level: Level) -> Result<Fader, AppError> {
    Ok(match level {
        Level::To(fader) => fader,
        Level::By(_) if current == Fader::MIN => current,
        Level::By(db) => Fader::from_db(current.to_db() + db)?,
    })
}

#[derive(Debug)]
pub struct Macros<M> {
    /// Para que las escuchas enlazadas sigan a lo que cambie.
    mix: TechnicianMix<M>,
    port: Arc<M>,
}

impl<M: MixerPort> Macros<M> {
    /// `port` debe avisar a quien pulsa la macro: no sabe que va a cambiar.
    pub fn new(mix: TechnicianMix<M>, port: Arc<M>) -> Self {
        Self { mix, port }
    }

    pub async fn run(&self, steps: &[Step]) -> Ran {
        let mut done = Vec::new();
        for &step in steps {
            match self.step(step).await {
                Ok(changed) => done.extend(changed),
                Err(e) => {
                    return Ran {
                        done,
                        failed: Some(e),
                    }
                }
            }
        }
        Ran { done, failed: None }
    }

    /// `None` si ya estaba asi.
    async fn step(&self, step: Step) -> Result<Option<Done>, AppError> {
        Ok(match step {
            Step::Mute { channel, mute } => {
                let before = self.port.get_mute(channel).await?;
                if before == mute {
                    return Ok(None);
                }
                self.port.set_mute(channel, mute).await?;
                Some(Done {
                    before: Step::Mute {
                        channel,
                        mute: before,
                    },
                    after: step,
                })
            }
            Step::Fader { channel, level } => {
                let before = self.port.get_fader(channel).await?;
                let after = resolve(before, level)?;
                if before == after {
                    return Ok(None);
                }
                self.mix.set_fader(channel, after).await?;
                let at = |fader| Step::Fader {
                    channel,
                    level: Level::To(fader),
                };
                Some(Done {
                    before: at(before),
                    after: at(after),
                })
            }
            Step::Send {
                channel,
                bus,
                level,
            } => {
                if !channel.has_sends() {
                    return Err(AppError::InvalidInput("this strip has no sends"));
                }
                let before = self.port.get_send_level(channel, bus).await?;
                let after = resolve(before, level)?;
                if before == after {
                    return Ok(None);
                }
                self.mix.set_send(channel, bus, after).await?;
                let at = |fader| Step::Send {
                    channel,
                    bus,
                    level: Level::To(fader),
                };
                Some(Done {
                    before: at(before),
                    after: at(after),
                })
            }
        })
    }
}
