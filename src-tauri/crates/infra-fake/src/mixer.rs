use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

use xair_application::{MixerEvent, MixerPort, PortError};
use xair_domain::{
    BusId, ChannelColor, ChannelId, ChannelName, EffectType, Fader, FxId, FxParam, Gain,
    InsertSlot, Mute, Pan, ParamValue, SendTap,
};

#[derive(Debug, Default)]
struct State {
    faders: HashMap<ChannelId, Fader>,
    mutes: HashMap<ChannelId, Mute>,
    names: HashMap<ChannelId, ChannelName>,
    colors: HashMap<ChannelId, ChannelColor>,
    pans: HashMap<ChannelId, Pan>,
    solos: HashSet<ChannelId>,
    linked: HashSet<ChannelId>,
    sources: HashMap<ChannelId, u8>,
    gains: HashMap<ChannelId, Gain>,
    phantoms: HashSet<ChannelId>,
    send_levels: HashMap<(ChannelId, BusId), Fader>,
    send_taps: HashMap<(ChannelId, BusId), SendTap>,
    fx_send_levels: HashMap<(ChannelId, FxId), Fader>,
    fx_send_taps: HashMap<(ChannelId, FxId), SendTap>,
    effects: HashMap<FxId, EffectType>,
    effect_params: HashMap<(FxId, FxParam), ParamValue>,
    insert_slots: HashMap<ChannelId, InsertSlot>,
    insert_on: HashMap<ChannelId, bool>,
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
/// nombre, con el color 0 y el panorama en el centro.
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

    /// Simula que el bus `channel` esta enlazado con su pareja.
    pub fn simulate_stereo_link(&self, channel: ChannelId) {
        let odd = channel.stereo_pair().map_or(channel, |(odd, _)| odd);
        self.lock().linked.insert(odd);
    }

    /// Simula que en la mesa se cambia la entrada fisica de una tira (desde 0).
    pub fn simulate_input_source(&self, channel: ChannelId, source: u8) {
        self.lock().sources.insert(channel, source);
    }

    pub fn send_level(&self, channel: ChannelId, bus: BusId) -> Fader {
        self.lock()
            .send_levels
            .get(&(channel, bus))
            .copied()
            .unwrap_or(Fader::MIN)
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

    async fn set_pan(&self, channel: ChannelId, pan: Pan) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.pans.insert(channel, pan);
        Ok(())
    }

    async fn get_pan(&self, channel: ChannelId) -> Result<Pan, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        Ok(state.pans.get(&channel).copied().unwrap_or(Pan::CENTER))
    }

    async fn set_solo(&self, channel: ChannelId, on: bool) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        if on {
            state.solos.insert(channel);
        } else {
            state.solos.remove(&channel);
        }
        Ok(())
    }

    async fn get_solo(&self, channel: ChannelId) -> Result<bool, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        Ok(state.solos.contains(&channel))
    }

    async fn clear_solos(&self) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.solos.clear();
        Ok(())
    }

    async fn set_stereo_link(&self, channel: ChannelId, linked: bool) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        let odd = channel.stereo_pair().map_or(channel, |(odd, _)| odd);
        if linked {
            state.linked.insert(odd);
        } else {
            state.linked.remove(&odd);
        }
        Ok(())
    }

    async fn get_stereo_link(&self, channel: ChannelId) -> Result<bool, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        let odd = channel.stereo_pair().map_or(channel, |(odd, _)| odd);
        Ok(state.linked.contains(&odd))
    }

    /// Por defecto cada entrada usa la de su numero.
    async fn get_input_source(&self, channel: ChannelId) -> Result<u8, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        let own = channel.preamp().map_or(0, |n| n - 1);
        Ok(state.sources.get(&channel).copied().unwrap_or(own))
    }

    async fn set_gain(&self, channel: ChannelId, gain: Gain) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.gains.insert(channel, gain);
        Ok(())
    }

    async fn get_gain(&self, channel: ChannelId) -> Result<Gain, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        match state.gains.get(&channel) {
            Some(gain) => Ok(*gain),
            None => Gain::from_db(0.0).map_err(|e| PortError::Protocol(e.to_string())),
        }
    }

    async fn set_phantom(&self, channel: ChannelId, on: bool) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        if on {
            state.phantoms.insert(channel);
        } else {
            state.phantoms.remove(&channel);
        }
        Ok(())
    }

    async fn get_phantom(&self, channel: ChannelId) -> Result<bool, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        Ok(state.phantoms.contains(&channel))
    }

    async fn set_send_level(
        &self,
        channel: ChannelId,
        bus: BusId,
        level: Fader,
    ) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.send_levels.insert((channel, bus), level);
        Ok(())
    }

    async fn get_send_level(&self, channel: ChannelId, bus: BusId) -> Result<Fader, PortError> {
        self.lock().ensure_online()?;
        Ok(self.send_level(channel, bus))
    }

    async fn set_send_tap(
        &self,
        channel: ChannelId,
        bus: BusId,
        tap: SendTap,
    ) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.send_taps.insert((channel, bus), tap);
        Ok(())
    }

    async fn get_send_tap(&self, channel: ChannelId, bus: BusId) -> Result<SendTap, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        Ok(state
            .send_taps
            .get(&(channel, bus))
            .copied()
            .unwrap_or_default())
    }

    async fn set_fx_send_level(
        &self,
        channel: ChannelId,
        fx: FxId,
        level: Fader,
    ) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.fx_send_levels.insert((channel, fx), level);
        Ok(())
    }

    async fn get_fx_send_level(&self, channel: ChannelId, fx: FxId) -> Result<Fader, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        Ok(state
            .fx_send_levels
            .get(&(channel, fx))
            .copied()
            .unwrap_or(Fader::MIN))
    }

    async fn set_fx_send_tap(
        &self,
        channel: ChannelId,
        fx: FxId,
        tap: SendTap,
    ) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.fx_send_taps.insert((channel, fx), tap);
        Ok(())
    }

    async fn get_fx_send_tap(&self, channel: ChannelId, fx: FxId) -> Result<SendTap, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        Ok(state
            .fx_send_taps
            .get(&(channel, fx))
            .copied()
            .unwrap_or_default())
    }

    async fn set_effect_type(&self, fx: FxId, effect: EffectType) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.effects.insert(fx, effect);
        // Un algoritmo recien cargado empieza con sus valores por defecto.
        state.effect_params.retain(|(of, _), _| *of != fx);
        Ok(())
    }

    async fn get_effect_type(&self, fx: FxId) -> Result<EffectType, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        Ok(state.effects.get(&fx).copied().unwrap_or_default())
    }

    async fn set_effect_param(
        &self,
        fx: FxId,
        param: FxParam,
        value: ParamValue,
    ) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.effect_params.insert((fx, param), value);
        Ok(())
    }

    async fn get_effect_param(&self, fx: FxId, param: FxParam) -> Result<ParamValue, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        let value = state.effect_params.get(&(fx, param)).copied();
        Ok(value.unwrap_or(ParamValue::Level(0.5)))
    }

    async fn set_insert_slot(&self, channel: ChannelId, slot: InsertSlot) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.insert_slots.insert(channel, slot);
        Ok(())
    }

    async fn get_insert_slot(&self, channel: ChannelId) -> Result<InsertSlot, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        Ok(state
            .insert_slots
            .get(&channel)
            .copied()
            .unwrap_or_default())
    }

    async fn set_insert_on(&self, channel: ChannelId, on: bool) -> Result<(), PortError> {
        let mut state = self.lock();
        state.ensure_online()?;
        state.insert_on.insert(channel, on);
        Ok(())
    }

    async fn get_insert_on(&self, channel: ChannelId) -> Result<bool, PortError> {
        let state = self.lock();
        state.ensure_online()?;
        Ok(state.insert_on.get(&channel).copied().unwrap_or(false))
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
