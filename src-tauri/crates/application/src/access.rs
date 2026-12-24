//! Spec 076: lo que un musico puede ver y tocar. El limite se comprueba aqui,
//! nunca solo en la pantalla de su movil (ADR 0006).

use std::sync::Arc;

use xair_domain::{BusId, ChannelColor, ChannelId, ChannelName, DomainError, Fader, Mute};

use crate::{AppError, GetSends, MixerEvent, MixerPort, PortError, SendState};

/// Permisos de un musico sobre su escucha.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grant {
    pub bus: BusId,
    /// Puede tocar el volumen y el mute de su bus.
    pub master: bool,
    /// Hasta donde puede subir cada canal. Lo que ya este por encima solo se
    /// puede bajar.
    pub ceiling: Fader,
    /// La escucha repite a otra y la lleva el tecnico (spec 060): no se tocan
    /// sus envios.
    pub locked: bool,
}

impl Grant {
    /// Su bus, con el volumen general y sin tope.
    pub fn full(bus: BusId) -> Self {
        Self {
            bus,
            master: true,
            ceiling: Fader::MAX,
            locked: false,
        }
    }

    fn is_own_bus(&self, channel: ChannelId) -> bool {
        self.bus.channel().is_ok_and(|own| own == channel)
    }

    /// Si un cambio de la mesa le incumbe: lo de su bus, y el nombre, color y
    /// mute de lo que puede oir en el.
    pub fn sees(&self, event: &MixerEvent) -> bool {
        match *event {
            MixerEvent::SendLevelChanged { channel, bus, .. } => {
                bus == self.bus && channel.has_sends()
            }
            MixerEvent::FaderChanged { channel, .. } => self.is_own_bus(channel),
            MixerEvent::MuteChanged { channel, .. }
            | MixerEvent::NameChanged { channel, .. }
            | MixerEvent::ColorChanged { channel, .. } => {
                channel.has_sends() || self.is_own_bus(channel)
            }
            _ => false,
        }
    }
}

/// Pasos de "Mas de mi" y "Menos de mi" (spec 100), en dB: lo suyo se mueve el
/// doble que el resto, en sentido contrario.
const OWN_STEP_DB: f32 = 2.0;
const REST_STEP_DB: f32 = 1.0;
/// Donde entra un canal suyo que estaba apagado al pedir mas.
const WAKE_DB: f32 = -30.0;

/// Lo que ha hecho un "Mas de mi".
#[derive(Debug, Clone, PartialEq)]
pub struct Nudge {
    /// Los envios que han cambiado.
    pub sends: Vec<(ChannelId, Fader)>,
    /// Se pedia mas y nada de lo suyo ha podido subir.
    pub at_ceiling: bool,
}

/// El envio tras moverlo `step` dB. Subir respeta el tope; bajar nunca apaga.
fn nudged(current: Fader, step: f32, ceiling: Fader) -> Result<Fader, DomainError> {
    let target = Fader::from_db(current.to_db() + step)?;
    Ok(if step > 0.0 {
        // Lo que ya estuviera por encima del tope se queda donde esta.
        let limit = if current.value() > ceiling.value() {
            current
        } else {
            ceiling
        };
        if target.value() > limit.value() {
            limit
        } else {
            target
        }
    } else if target == Fader::MIN {
        current
    } else {
        target
    })
}

fn require_unlocked(grant: &Grant) -> Result<(), AppError> {
    if grant.locked {
        Err(AppError::InvalidInput("the technician leads this mix"))
    } else {
        Ok(())
    }
}

/// Como se ve una tira desde una escucha.
#[derive(Debug, Clone, PartialEq)]
pub struct StripLabel {
    pub channel: ChannelId,
    pub name: ChannelName,
    pub color: ChannelColor,
    pub mute: Mute,
    /// Solo del propio bus: los faders principales no son cosa del musico.
    pub fader: Option<Fader>,
}

/// La escucha de un musico.
#[derive(Debug)]
pub struct MusicianMix<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> MusicianMix<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Lo que puede oir (con nombre, color y mute) y su propio bus.
    pub async fn strips(&self, grant: &Grant) -> Result<Vec<StripLabel>, AppError> {
        let own = grant.bus.channel()?;
        let mut out = Vec::new();
        for channel in ChannelId::strips().filter(|c| c.has_sends() || *c == own) {
            match self.label(channel, channel == own).await {
                Ok(strip) => out.push(strip),
                // Como en `GetStrips`: solo las entradas tienen que responder.
                Err(PortError::Timeout) if !channel.is_input() => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(out)
    }

    async fn label(&self, channel: ChannelId, own: bool) -> Result<StripLabel, PortError> {
        let mute = self.mixer.get_mute(channel).await?;
        let fader = if own {
            Some(self.mixer.get_fader(channel).await?)
        } else {
            None
        };
        let name = match self.mixer.get_name(channel).await {
            Err(PortError::Timeout) if !channel.is_input() => ChannelName::default(),
            other => other?,
        };
        let color = match self.mixer.get_color(channel).await {
            Err(PortError::Timeout) if !channel.is_input() => ChannelColor::default(),
            other => other?,
        };
        Ok(StripLabel {
            channel,
            name,
            color,
            mute,
            fader,
        })
    }

    pub async fn sends(&self, grant: &Grant) -> Result<Vec<SendState>, AppError> {
        GetSends::new(Arc::clone(&self.mixer))
            .to_bus(grant.bus)
            .await
    }

    /// Cambia cuanto se oye `channel` en su bus. Devuelve lo que se ha puesto,
    /// que puede ser menos de lo pedido por el tope.
    pub async fn set_send(
        &self,
        grant: &Grant,
        channel: ChannelId,
        level: Fader,
    ) -> Result<Fader, AppError> {
        if !channel.has_sends() {
            return Err(AppError::InvalidInput("this strip has no sends"));
        }
        require_unlocked(grant)?;
        let mut level = level;
        if level.value() > grant.ceiling.value() {
            let current = self.mixer.get_send_level(channel, grant.bus).await?;
            let limit = if current.value() > grant.ceiling.value() {
                current
            } else {
                grant.ceiling
            };
            if level.value() > limit.value() {
                level = limit;
            }
        }
        self.mixer.set_send_level(channel, grant.bus, level).await?;
        Ok(level)
    }

    /// Spec 100: sube (`up`) o baja lo de `own` respecto al resto en su bus.
    pub async fn more_of_me(
        &self,
        grant: &Grant,
        own: &[ChannelId],
        up: bool,
    ) -> Result<Nudge, AppError> {
        require_unlocked(grant)?;
        if !own.iter().any(|c| c.has_sends()) {
            return Err(AppError::InvalidInput("no channel is marked as yours"));
        }
        let direction = if up { 1.0 } else { -1.0 };
        let mut sends = Vec::new();
        let mut own_raised = false;
        for channel in ChannelId::strips().filter(|c| c.has_sends()) {
            let current = match self.mixer.get_send_level(channel, grant.bus).await {
                Err(PortError::Timeout) if !channel.is_input() => continue,
                other => other?,
            };
            let mine = own.contains(&channel);
            let next = if current == Fader::MIN {
                // Lo que no se oye no se toca, salvo lo suyo al pedir mas.
                if !(mine && up) {
                    continue;
                }
                Fader::from_db(WAKE_DB)?
            } else {
                let step = if mine { OWN_STEP_DB } else { -REST_STEP_DB };
                nudged(current, step * direction, grant.ceiling)?
            };
            if next != current {
                self.mixer.set_send_level(channel, grant.bus, next).await?;
                own_raised |= mine && next.value() > current.value();
                sends.push((channel, next));
            }
        }
        Ok(Nudge {
            sends,
            at_ceiling: up && !own_raised,
        })
    }

    pub async fn set_master(&self, grant: &Grant, fader: Fader) -> Result<(), AppError> {
        self.require_master(grant)?;
        self.mixer.set_fader(grant.bus.channel()?, fader).await?;
        Ok(())
    }

    pub async fn toggle_master_mute(&self, grant: &Grant) -> Result<Mute, AppError> {
        self.require_master(grant)?;
        let channel = grant.bus.channel()?;
        let next = self.mixer.get_mute(channel).await?.toggled();
        self.mixer.set_mute(channel, next).await?;
        Ok(next)
    }

    fn require_master(&self, grant: &Grant) -> Result<(), AppError> {
        if grant.master {
            Ok(())
        } else {
            Err(AppError::InvalidInput(
                "this musician cannot change the bus volume",
            ))
        }
    }
}
