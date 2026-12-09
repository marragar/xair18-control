use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

use xair_application::{MixerEvent, MixerPort, PortError};
use xair_domain::{ChannelId, Fader, Mute};

#[derive(Debug, Default)]
struct State {
    faders: HashMap<ChannelId, Fader>,
    mutes: HashMap<ChannelId, Mute>,
    events: VecDeque<MixerEvent>,
    offline: bool,
    keepalives: usize,
}

impl State {
    fn ensure_online(&self) -> Result<(), PortError> {
        if self.offline {
            Err(PortError::NotConnected)
        } else {
            Ok(())
        }
    }
}

/// Mezclador en memoria. Estado inicial: faders a `-inf`, canales sin mute.
///
/// Como el X Air real, NO notifica como evento los cambios hechos por el
/// propio cliente; usa `simulate_remote_*` para simular otro cliente.
#[derive(Debug, Default)]
pub struct FakeMixer {
    state: Mutex<State>,
}

impl FakeMixer {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Simula perdida de conexion: todas las operaciones fallan.
    pub fn set_offline(&self, offline: bool) {
        self.lock().offline = offline;
    }

    pub fn fader(&self, channel: ChannelId) -> Fader {
        self.lock()
            .faders
            .get(&channel)
            .copied()
            .unwrap_or(Fader::MIN)
    }

    pub fn mute(&self, channel: ChannelId) -> Mute {
        self.lock()
            .mutes
            .get(&channel)
            .copied()
            .unwrap_or(Mute::UNMUTED)
    }

    /// Numero de keepalives recibidos.
    pub fn keepalive_count(&self) -> usize {
        self.lock().keepalives
    }

    /// Simula que otro cliente (o la superficie fisica) mueve un fader.
    pub fn simulate_remote_fader(&self, channel: ChannelId, fader: Fader) {
        let mut state = self.lock();
        state.faders.insert(channel, fader);
        state
            .events
            .push_back(MixerEvent::FaderChanged { channel, fader });
    }

    /// Simula que otro cliente cambia un mute.
    pub fn simulate_remote_mute(&self, channel: ChannelId, mute: Mute) {
        let mut state = self.lock();
        state.mutes.insert(channel, mute);
        state
            .events
            .push_back(MixerEvent::MuteChanged { channel, mute });
    }
}

impl MixerPort for FakeMixer {
    async fn set_fader(&self, channel: ChannelId, fader: Fader) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.faders.insert(channel, fader);
        Ok(())
    }

    async fn get_fader(&self, channel: ChannelId) -> Result<Fader, PortError> {
        self.lock().ensure_online()?;
        Ok(self.fader(channel))
    }

    async fn set_mute(&self, channel: ChannelId, mute: Mute) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.mutes.insert(channel, mute);
        Ok(())
    }

    async fn get_mute(&self, channel: ChannelId) -> Result<Mute, PortError> {
        self.lock().ensure_online()?;
        Ok(self.mute(channel))
    }

    async fn keepalive(&self) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.keepalives += 1;
        Ok(())
    }

    /// No bloquea: si no hay eventos pendientes devuelve `PortError::Timeout`.
    async fn next_event(&self) -> Result<MixerEvent, PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.events.pop_front().ok_or(PortError::Timeout)
    }
}
