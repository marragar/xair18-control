//! Efectos: lo que se les manda (spec 028) y que algoritmo tienen (spec 036).

use std::sync::Arc;

use xair_domain::{ChannelId, EffectType, Fader, FxId, SendTap};

use crate::{AppError, MixerPort, PortError};

/// Envio de una tira a un efecto.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FxSendState {
    pub channel: ChannelId,
    pub fx: FxId,
    pub level: Fader,
    pub tap: SendTap,
}

/// Los envios a los 4 efectos. Se leen cuando se van a ver, como los de los
/// buses (spec 027).
#[derive(Debug)]
pub struct FxSends<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> FxSends<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Lo que manda una tira a cada uno de los 4 efectos.
    pub async fn of_channel(&self, channel: ChannelId) -> Result<Vec<FxSendState>, AppError> {
        require_fx_sends(channel)?;
        let mut out = Vec::new();
        for fx in FxId::all() {
            out.extend(self.read(channel, fx).await?);
        }
        Ok(out)
    }

    /// Quien manda a un efecto, y cuanto.
    pub async fn to_fx(&self, fx: FxId) -> Result<Vec<FxSendState>, AppError> {
        let mut out = Vec::new();
        for channel in ChannelId::strips().filter(|c| c.has_fx_sends()) {
            out.extend(self.read(channel, fx).await?);
        }
        Ok(out)
    }

    pub async fn set_level(
        &self,
        channel: ChannelId,
        fx: FxId,
        level: Fader,
    ) -> Result<(), AppError> {
        require_fx_sends(channel)?;
        self.mixer.set_fx_send_level(channel, fx, level).await?;
        Ok(())
    }

    pub async fn set_tap(&self, channel: ChannelId, fx: FxId, tap: u8) -> Result<(), AppError> {
        let tap = SendTap::from_index(tap)?;
        require_fx_sends(channel)?;
        self.mixer.set_fx_send_tap(channel, fx, tap).await?;
        Ok(())
    }

    /// Las entradas tienen que responder; el aux in, si no contesta, se omite.
    async fn read(&self, channel: ChannelId, fx: FxId) -> Result<Option<FxSendState>, AppError> {
        let read = async {
            Ok::<_, PortError>(FxSendState {
                channel,
                fx,
                level: self.mixer.get_fx_send_level(channel, fx).await?,
                tap: self.mixer.get_fx_send_tap(channel, fx).await?,
            })
        };
        match read.await {
            Ok(send) => Ok(Some(send)),
            Err(PortError::Timeout) if !channel.is_input() => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
}

/// Los 4 procesadores.
#[derive(Debug)]
pub struct FxRack<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> FxRack<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// El algoritmo de cada procesador. El que no conteste se omite.
    pub async fn effects(&self) -> Result<Vec<(FxId, EffectType)>, AppError> {
        let mut out = Vec::new();
        for fx in FxId::all() {
            match self.mixer.get_effect_type(fx).await {
                Ok(effect) => out.push((fx, effect)),
                Err(PortError::Timeout) => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(out)
    }

    pub async fn load(&self, fx: FxId, effect: u8) -> Result<(), AppError> {
        let effect = EffectType::new(effect)?;
        self.mixer.set_effect_type(fx, effect).await?;
        Ok(())
    }
}

fn require_fx_sends(channel: ChannelId) -> Result<(), AppError> {
    if channel.has_fx_sends() {
        Ok(())
    } else {
        Err(AppError::InvalidInput("this strip has no effect sends"))
    }
}
