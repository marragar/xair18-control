//! Estado de la app: casos de uso ya construidos con sus adaptadores.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use xair_application::{
    AppError, ApplyDesk, ClearSolos, CompareDesk, DeleteSnapshot, DiscoverMixers, FindMixer,
    GetCurrentSnapshot, GetParams, GetSends, GetSnapshots, GetStrips, LoadSnapshot, NextMeters,
    NextMixerEvent, PortError, ReadDesk, RenameSnapshot, SaveSnapshot, SetChannelColor,
    SetChannelFader, SetChannelName, SetChannelPan, SetGain, SetParam, SetPhantom, SetSendLevel,
    SetSendTap, SetSolo, ToggleMute, WatchMeters,
};
use xair_infra_osc::{spawn_keepalive, OscDiscovery, OscMixer, KEEPALIVE_INTERVAL};

use crate::dto::{MetersDto, MixerEventDto};
use crate::{METERS_EVENT, MIXER_EVENT};

pub struct AppState {
    pub discover: DiscoverMixers<OscDiscovery>,
    pub find: FindMixer<OscDiscovery>,
    /// El mismo adaptador que usan `discover` y `find`: recuerda por que interfaz
    /// respondio cada mezclador (spec 001, RF-10).
    discovery: Arc<OscDiscovery>,
    session: Mutex<Option<Arc<Session>>>,
}

impl AppState {
    pub fn new() -> Self {
        let discovery = Arc::new(OscDiscovery::broadcast());
        Self {
            discover: DiscoverMixers::new(Arc::clone(&discovery)),
            find: FindMixer::new(Arc::clone(&discovery)),
            discovery,
            session: Mutex::new(None),
        }
    }

    /// IP local por la que conviene hablar con el mezclador `ip`.
    pub fn local_addr_for(&self, ip: IpAddr) -> Option<IpAddr> {
        self.discovery.local_addr_for(ip)
    }

    /// Sesion activa. Se clona el `Arc` y se suelta el lock enseguida para
    /// no bloquear otros comandos mientras se habla con la mesa.
    pub async fn session(&self) -> Result<Arc<Session>, String> {
        self.session
            .lock()
            .await
            .clone()
            .ok_or_else(|| "no hay ningun mezclador conectado".to_owned())
    }

    /// Sustituye la sesion. La anterior se cierra al soltar su ultimo `Arc`.
    pub async fn replace_session(&self, session: Option<Session>) {
        *self.session.lock().await = session.map(Arc::new);
    }
}

/// Conexion activa con un mezclador.
pub struct Session {
    pub set_fader: SetChannelFader<OscMixer>,
    pub toggle_mute: ToggleMute<OscMixer>,
    pub get_strips: GetStrips<OscMixer>,
    pub set_name: SetChannelName<OscMixer>,
    pub set_color: SetChannelColor<OscMixer>,
    pub set_pan: SetChannelPan<OscMixer>,
    pub set_gain: SetGain<OscMixer>,
    pub set_phantom: SetPhantom<OscMixer>,
    pub set_solo: SetSolo<OscMixer>,
    pub clear_solos: ClearSolos<OscMixer>,
    pub get_sends: GetSends<OscMixer>,
    pub set_send_level: SetSendLevel<OscMixer>,
    pub set_send_tap: SetSendTap<OscMixer>,
    pub watch_meters: WatchMeters<OscMixer>,
    pub get_params: GetParams<OscMixer>,
    pub set_param: SetParam<OscMixer>,
    pub get_snapshots: GetSnapshots<OscMixer>,
    pub get_current_snapshot: GetCurrentSnapshot<OscMixer>,
    pub load_snapshot: LoadSnapshot<OscMixer>,
    pub save_snapshot: SaveSnapshot<OscMixer>,
    pub rename_snapshot: RenameSnapshot<OscMixer>,
    pub delete_snapshot: DeleteSnapshot<OscMixer>,
    pub read_desk: ReadDesk<OscMixer>,
    pub apply_desk: ApplyDesk<OscMixer>,
    pub compare_desk: CompareDesk<OscMixer>,
    keepalive: JoinHandle<()>,
    events: JoinHandle<()>,
    meters: JoinHandle<()>,
}

impl Session {
    /// Conecta y arranca keepalive (`/xremote`) y reenvio de eventos.
    /// Debe llamarse desde un comando async (runtime tokio de Tauri).
    pub async fn connect(
        app: AppHandle,
        addr: SocketAddr,
        local: Option<IpAddr>,
    ) -> Result<Self, AppError> {
        let mixer = Arc::new(OscMixer::connect_from(addr, local).await?);
        let keepalive = spawn_keepalive(Arc::clone(&mixer), KEEPALIVE_INTERVAL);
        let app_meters = app.clone();
        let events = tokio::spawn(forward_events(app, NextMixerEvent::new(Arc::clone(&mixer))));
        let meters = tokio::spawn(forward_meters(
            app_meters,
            NextMeters::new(Arc::clone(&mixer)),
        ));
        Ok(Self {
            set_fader: SetChannelFader::new(Arc::clone(&mixer)),
            toggle_mute: ToggleMute::new(Arc::clone(&mixer)),
            set_name: SetChannelName::new(Arc::clone(&mixer)),
            set_color: SetChannelColor::new(Arc::clone(&mixer)),
            set_pan: SetChannelPan::new(Arc::clone(&mixer)),
            set_solo: SetSolo::new(Arc::clone(&mixer)),
            clear_solos: ClearSolos::new(Arc::clone(&mixer)),
            set_gain: SetGain::new(Arc::clone(&mixer)),
            set_phantom: SetPhantom::new(Arc::clone(&mixer)),
            get_sends: GetSends::new(Arc::clone(&mixer)),
            set_send_level: SetSendLevel::new(Arc::clone(&mixer)),
            set_send_tap: SetSendTap::new(Arc::clone(&mixer)),
            watch_meters: WatchMeters::new(Arc::clone(&mixer)),
            get_params: GetParams::new(Arc::clone(&mixer)),
            set_param: SetParam::new(Arc::clone(&mixer)),
            get_snapshots: GetSnapshots::new(Arc::clone(&mixer)),
            get_current_snapshot: GetCurrentSnapshot::new(Arc::clone(&mixer)),
            load_snapshot: LoadSnapshot::new(Arc::clone(&mixer)),
            save_snapshot: SaveSnapshot::new(Arc::clone(&mixer)),
            rename_snapshot: RenameSnapshot::new(Arc::clone(&mixer)),
            delete_snapshot: DeleteSnapshot::new(Arc::clone(&mixer)),
            read_desk: ReadDesk::new(Arc::clone(&mixer)),
            apply_desk: ApplyDesk::new(Arc::clone(&mixer)),
            compare_desk: CompareDesk::new(Arc::clone(&mixer)),
            get_strips: GetStrips::new(mixer),
            keepalive,
            events,
            meters,
        })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.keepalive.abort();
        self.events.abort();
        self.meters.abort();
    }
}

async fn forward_events(app: AppHandle, next: NextMixerEvent<OscMixer>) {
    loop {
        match next.execute().await {
            Ok(event) => {
                // Si no hay ventana escuchando no es un error.
                let _ = app.emit(MIXER_EVENT, MixerEventDto::from_event(&event));
            }
            Err(AppError::Port(PortError::NotConnected)) => break,
            // Errores puntuales: pausa breve para no girar en vacio.
            Err(_) => tokio::time::sleep(Duration::from_millis(50)).await,
        }
    }
}

async fn forward_meters(app: AppHandle, next: NextMeters<OscMixer>) {
    loop {
        match next.execute().await {
            Ok(frame) => {
                let _ = app.emit(METERS_EVENT, MetersDto::from(&frame));
            }
            Err(AppError::Port(PortError::NotConnected)) => break,
            Err(_) => tokio::time::sleep(Duration::from_millis(50)).await,
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
