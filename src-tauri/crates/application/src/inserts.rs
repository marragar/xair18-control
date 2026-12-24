//! Efectos puestos como insert en una tira (spec 029).

use std::sync::Arc;

use xair_domain::{ChannelId, InsertSlot};

use crate::{AppError, MixerPort, PortError};

/// El insert de una tira.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InsertState {
    pub channel: ChannelId,
    pub slot: InsertSlot,
    pub on: bool,
}

/// Los inserts de todas las tiras que tienen. Se leen juntos porque para
/// elegir un hueco hay que saber cuales estan ocupados.
#[derive(Debug)]
pub struct Inserts<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> Inserts<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    /// Las entradas tienen que responder; buses y master, si no contestan, se
    /// omiten.
    pub async fn all(&self) -> Result<Vec<InsertState>, AppError> {
        let mut out = Vec::new();
        for channel in ChannelId::strips().filter(|c| c.insert_slots() > 0) {
            match self.read(channel).await {
                Ok(insert) => out.push(insert),
                Err(PortError::Timeout) if !channel.is_input() => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(out)
    }

    pub async fn assign(&self, channel: ChannelId, slot: u8) -> Result<(), AppError> {
        require_insert(channel)?;
        let slot = InsertSlot::new(slot)?;
        if slot.index() > channel.insert_slots() {
            return Err(AppError::InvalidInput("this strip has no such insert slot"));
        }
        self.mixer.set_insert_slot(channel, slot).await?;
        Ok(())
    }

    pub async fn set_on(&self, channel: ChannelId, on: bool) -> Result<(), AppError> {
        require_insert(channel)?;
        self.mixer.set_insert_on(channel, on).await?;
        Ok(())
    }

    async fn read(&self, channel: ChannelId) -> Result<InsertState, PortError> {
        Ok(InsertState {
            channel,
            slot: self.mixer.get_insert_slot(channel).await?,
            on: self.mixer.get_insert_on(channel).await?,
        })
    }
}

fn require_insert(channel: ChannelId) -> Result<(), AppError> {
    if channel.insert_slots() > 0 {
        Ok(())
    } else {
        Err(AppError::InvalidInput("this strip has no insert"))
    }
}
