use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

use xair_application::{MixerEvent, MixerPort, PortError};
use xair_domain::{ChannelColor, ChannelId, ChannelName, Fader, Mute};

#[derive(Debug, Default)]
struct State {
    faders: HashMap<ChannelId, Fader>,
    mutes: HashMap<ChannelId, Mute>,
    names: HashMap<ChannelId, ChannelName>,
    colors: HashMap<ChannelId, ChannelColor>,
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

/// Mezclador en memoria. Estado inicial: faders a `-inf`, canales sin mute, sin
/// nombre y con el color 0.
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

    /// Simula que otro cliente cambia el nombre.
    pub fn simulate_remote_name(&self, channel: ChannelId, name: ChannelName) {
        let mut state = self.lock();
        state.names.insert(channel, name.clone());
        state
            .events
            .push_back(MixerEvent::NameChanged { channel, name });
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

    async fn set_name(&self, channel: ChannelId, name: ChannelName) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.names.insert(channel, name);
        Ok(())
    }

    async fn get_name(&self, channel: ChannelId) -> Result<ChannelName, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        match state.names.get(&channel) {
            Some(name) => Ok(name.clone()),
            None => ChannelName::new("").map_err(|e| PortError::Protocol(e.to_string())),
        }
    }

    async fn set_color(&self, channel: ChannelId, color: ChannelColor) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.colors.insert(channel, color);
        Ok(())
    }

    async fn get_color(&self, channel: ChannelId) -> Result<ChannelColor, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        Ok(state.colors.get(&channel).copied().unwrap_or_default())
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
