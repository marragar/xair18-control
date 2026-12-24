//! Spec 060: copiar, reiniciar y enlazar escuchas. La mesa no sabe de enlaces:
//! los mantiene la app, y solo propaga lo que mueve el tecnico.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xair_domain::{BusId, ChannelId, Fader, Mute};

use crate::{AppError, MixerPort, PortError};

/// Margen para reconocer lo que se escribio: la mesa redondea lo que se le
/// manda, y el paso mas grueso de un envio es 1/160.
const SAME: f32 = 0.004;

/// De donde salen los niveles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixSource {
    /// Los faders de la mezcla principal.
    Main,
    Bus(BusId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkMode {
    /// Repite cada cambio y no se puede tocar.
    Exact,
    /// Se mueve los mismos dB, conservando la diferencia.
    Relative,
}

/// La escucha `bus` sigue a `from`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Link {
    pub bus: BusId,
    pub from: MixSource,
    pub mode: LinkMode,
}

/// Diferencia que se esta manteniendo en un envio.
#[derive(Debug, Clone, Copy)]
struct Offset {
    db: f32,
    /// Lo ultimo que se escribio; si ya no esta, alguien lo ha retocado.
    written: Fader,
}

#[derive(Debug, Default)]
struct LinksState {
    links: Vec<Link>,
    offsets: HashMap<(BusId, ChannelId), Offset>,
}

/// Los enlaces activos.
#[derive(Debug, Default)]
pub struct Links(Mutex<LinksState>);

impl Links {
    fn lock(&self) -> MutexGuard<'_, LinksState> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Cambia todos los enlaces. Una escucha sigue como mucho a una, y no puede
    /// mandar y seguir a la vez.
    pub fn replace(&self, links: &[Link]) -> Result<(), AppError> {
        for (at, link) in links.iter().enumerate() {
            if link.from == MixSource::Bus(link.bus) {
                return Err(AppError::InvalidInput("a mix cannot follow itself"));
            }
            if links[..at].iter().any(|other| other.bus == link.bus) {
                return Err(AppError::InvalidInput("a mix can only follow one"));
            }
            if links.iter().any(|o| o.from == MixSource::Bus(link.bus)) {
                return Err(AppError::InvalidInput(
                    "a mix cannot lead and follow at once",
                ));
            }
        }
        let mut state = self.lock();
        // Las diferencias de los enlaces que siguen igual no se olvidan.
        let kept: Vec<BusId> = links
            .iter()
            .filter(|l| state.links.contains(l))
            .map(|l| l.bus)
            .collect();
        state.offsets.retain(|(bus, _), _| kept.contains(bus));
        state.links = links.to_vec();
        Ok(())
    }

    /// Los buses que repiten a otro y no se pueden tocar.
    pub fn locked(&self) -> Vec<BusId> {
        self.lock()
            .links
            .iter()
            .filter(|l| l.mode == LinkMode::Exact)
            .map(|l| l.bus)
            .collect()
    }

    fn link_of(&self, bus: BusId) -> Option<Link> {
        self.lock().links.iter().find(|l| l.bus == bus).copied()
    }

    fn followers(&self, from: MixSource) -> Vec<Link> {
        let state = self.lock();
        state
            .links
            .iter()
            .filter(|l| l.from == from)
            .copied()
            .collect()
    }
}

/// Las escuchas tal y como las mueve el tecnico.
#[derive(Debug)]
pub struct TechnicianMix<M> {
    /// Por donde se escribe lo que se esta moviendo.
    mixer: Arc<M>,
    /// Por donde se escribe lo que cambia solo: quien lo mueve tambien tiene
    /// que enterarse.
    follow: Arc<M>,
    links: Arc<Links>,
}

impl<M: MixerPort> TechnicianMix<M> {
    pub fn new(mixer: Arc<M>, follow: Arc<M>, links: Arc<Links>) -> Self {
        Self {
            mixer,
            follow,
            links,
        }
    }

    pub async fn set_send(
        &self,
        channel: ChannelId,
        bus: BusId,
        level: Fader,
    ) -> Result<(), AppError> {
        if !channel.has_sends() {
            return Err(AppError::InvalidInput("this strip has no sends"));
        }
        self.require_free(bus)?;
        self.write(&self.mixer, channel, bus, level).await
    }

    pub async fn set_fader(&self, channel: ChannelId, fader: Fader) -> Result<(), AppError> {
        let followers = if channel.has_sends() {
            self.links.followers(MixSource::Main)
        } else {
            Vec::new()
        };
        if followers.is_empty() {
            self.mixer.set_fader(channel, fader).await?;
            return Ok(());
        }
        let before = self.mixer.get_fader(channel).await?;
        self.mixer.set_fader(channel, fader).await?;
        self.propagate(&followers, channel, before, fader).await
    }

    /// Deja en `to` los niveles de `from`. Con `mute`, los destinos quedan en
    /// silencio antes de tocar nada, para que nadie reciba un golpe.
    pub async fn copy(&self, from: MixSource, to: &[BusId], mute: bool) -> Result<(), AppError> {
        if to.is_empty() || to.iter().any(|b| from == MixSource::Bus(*b)) {
            return Err(AppError::InvalidInput("choose a different destination"));
        }
        for bus in to {
            // Repetir su propio origen no rompe un enlace.
            if !self.links.link_of(*bus).is_some_and(|l| l.from == from) {
                self.require_free(*bus)?;
            }
        }
        if mute {
            for bus in to {
                self.follow.set_mute(bus.channel()?, Mute::MUTED).await?;
            }
        }
        for channel in ChannelId::strips().filter(|c| c.has_sends()) {
            let level = match self.source_level(from, channel).await {
                Err(PortError::Timeout) if !channel.is_input() => continue,
                other => other?,
            };
            for bus in to {
                self.write(&self.follow, channel, *bus, level).await?;
            }
        }
        Ok(())
    }

    /// Apaga todos los envios de `buses`.
    pub async fn reset(&self, buses: &[BusId]) -> Result<(), AppError> {
        for bus in buses {
            self.require_free(*bus)?;
        }
        for channel in ChannelId::strips().filter(|c| c.has_sends()) {
            for bus in buses {
                // Leer antes marca el ritmo: la mesa descarta rafagas.
                match self.mixer.get_send_level(channel, *bus).await {
                    Ok(Fader::MIN) => {}
                    Ok(_) => {
                        self.write(&self.follow, channel, *bus, Fader::MIN).await?;
                    }
                    Err(PortError::Timeout) if !channel.is_input() => {}
                    Err(e) => return Err(e.into()),
                }
            }
        }
        Ok(())
    }

    fn require_free(&self, bus: BusId) -> Result<(), AppError> {
        if self.links.locked().contains(&bus) {
            Err(AppError::InvalidInput(
                "this mix copies another one; unlink it first",
            ))
        } else {
            Ok(())
        }
    }

    async fn source_level(&self, from: MixSource, channel: ChannelId) -> Result<Fader, PortError> {
        match from {
            MixSource::Main => self.mixer.get_fader(channel).await,
            MixSource::Bus(bus) => self.mixer.get_send_level(channel, bus).await,
        }
    }

    /// Escribe un envio y lo lleva a las escuchas que siguen a ese bus.
    async fn write(
        &self,
        port: &Arc<M>,
        channel: ChannelId,
        bus: BusId,
        level: Fader,
    ) -> Result<(), AppError> {
        let followers = self.links.followers(MixSource::Bus(bus));
        if followers.is_empty() {
            port.set_send_level(channel, bus, level).await?;
            return Ok(());
        }
        let before = self.mixer.get_send_level(channel, bus).await?;
        port.set_send_level(channel, bus, level).await?;
        self.propagate(&followers, channel, before, level).await
    }

    async fn propagate(
        &self,
        followers: &[Link],
        channel: ChannelId,
        before: Fader,
        after: Fader,
    ) -> Result<(), AppError> {
        for link in followers {
            let next = match link.mode {
                LinkMode::Exact => after,
                LinkMode::Relative => {
                    let current = self.follow.get_send_level(channel, link.bus).await?;
                    match self.keep(link.bus, channel, current, before, after)? {
                        Some(next) => next,
                        None => continue,
                    }
                }
            };
            self.follow.set_send_level(channel, link.bus, next).await?;
        }
        Ok(())
    }

    /// Donde dejar un envio que conserva la diferencia; `None` si no se toca.
    fn keep(
        &self,
        bus: BusId,
        channel: ChannelId,
        current: Fader,
        before: Fader,
        after: Fader,
    ) -> Result<Option<Fader>, AppError> {
        let mut state = self.links.lock();
        let key = (bus, channel);
        let known = state
            .offsets
            .get(&key)
            .filter(|o| (o.written.value() - current.value()).abs() < SAME)
            .map(|o| o.db);
        let offset = match known {
            Some(db) => db,
            None if current != Fader::MIN && before != Fader::MIN => {
                current.to_db() - before.to_db()
            }
            // Apagado a proposito, o sin referencia: se queda como esta.
            None => return Ok(None),
        };
        let next = if after == Fader::MIN {
            Fader::MIN
        } else {
            Fader::from_db(after.to_db() + offset)?
        };
        state.offsets.insert(
            key,
            Offset {
                db: offset,
                written: next,
            },
        );
        Ok(Some(next))
    }
}
