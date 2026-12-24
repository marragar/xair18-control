//! Spec 066: un canal colocado entre cuatro cajas. Dos buses enlazados hacen de
//! pareja de delante y de detras; el reparto delante/detras va en el nivel de
//! los envios y el izquierda/derecha en su paneo.

use std::sync::Arc;

use xair_domain::{BusId, ChannelId, Depth, Fader, Pan};

use crate::{AppError, GroupedMix, MixerPort};

/// Lo que hay puesto.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurroundState {
    /// Izquierda / derecha.
    pub x: Pan,
    /// `None` si el canal no manda nada a ninguna de las dos parejas.
    pub depth: Option<Depth>,
    pub front_linked: bool,
    pub rear_linked: bool,
}

/// Las dos parejas de buses, por su numero impar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Speakers {
    front: BusId,
    rear: BusId,
}

impl Speakers {
    pub fn new(front: BusId, rear: BusId) -> Result<Self, AppError> {
        if front.number() % 2 == 0 || rear.number() % 2 == 0 {
            return Err(AppError::InvalidInput(
                "a pair of buses starts at an odd one",
            ));
        }
        if front == rear {
            return Err(AppError::InvalidInput("front and rear are the same buses"));
        }
        Ok(Self { front, rear })
    }
}

fn require_sends(channel: ChannelId) -> Result<(), AppError> {
    if channel.has_sends() {
        Ok(())
    } else {
        Err(AppError::InvalidInput("this strip has no sends"))
    }
}

/// Los dos buses de la pareja que empieza en `odd`.
fn pair(odd: BusId) -> Result<[BusId; 2], AppError> {
    Ok([odd, BusId::new(odd.number() + 1)?])
}

#[derive(Debug)]
pub struct Surround<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> Surround<M> {
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    pub async fn read(
        &self,
        channel: ChannelId,
        speakers: Speakers,
    ) -> Result<SurroundState, AppError> {
        require_sends(channel)?;
        let mixer = self.mixer.as_ref();
        let front = mixer.get_send_level(channel, speakers.front).await?;
        let rear = mixer.get_send_level(channel, speakers.rear).await?;
        Ok(SurroundState {
            x: mixer.get_send_pan(channel, speakers.front).await?,
            depth: Depth::of(front, rear),
            front_linked: mixer.get_stereo_link(speakers.front.channel()?).await?,
            rear_linked: mixer.get_stereo_link(speakers.rear.channel()?).await?,
        })
    }

    /// Coloca el canal. Los envios van por `technician`, como cualquier otro
    /// (copias, grupos y diario). Devuelve como ha quedado cada uno.
    pub async fn place(
        &self,
        technician: &GroupedMix<M>,
        channel: ChannelId,
        speakers: Speakers,
        x: Pan,
        depth: Depth,
        gesture: u32,
    ) -> Result<Vec<(BusId, Fader)>, AppError> {
        require_sends(channel)?;
        let (front, rear) = depth.sends()?;
        let mut written = Vec::new();
        for (odd, level) in [(speakers.front, front), (speakers.rear, rear)] {
            self.mixer.set_send_pan(channel, odd, x).await?;
            // Los dos de la pareja, por si la mesa no iguala el segundo.
            for bus in pair(odd)? {
                technician.set_send(channel, bus, level, gesture).await?;
                written.push((bus, level));
            }
        }
        Ok(written)
    }
}
