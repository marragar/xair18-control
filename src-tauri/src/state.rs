//! Estado de la app: casos de uso ya construidos con sus adaptadores.

use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex as StdMutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter};
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use xair_application::{
    AnalyzeStrip, AppError, ApplyDesk, AssistedGain, Author, ClearSolos, CompareDesk,
    DeleteSnapshot, DiscoverMixers, FeedbackCut, FeedbackWatch, FindMixer, FxRack, FxSends,
    GetCurrentSnapshot, GetParams, GetRecallScope, GetRoutes, GetSends, GetSnapshots, GetStrips,
    GroupedMix, Groups, Inserts, Journal, Links, LoadSnapshot, Macros, MixerEvent, MusicianMix,
    NextMeters, NextMixerEvent, Observed, PortError, ReadDesk, RenameSnapshot, RoomEq,
    SaveSnapshot, SetChannelColor, SetChannelName, SetGain, SetParam, SetPhantom, SetRecallScope,
    SetRoute, SetSendTap, SetSolo, SetStereoLink, Surround, TechnicianMix, ToggleMute, Touched,
    WatchMeters,
};
use xair_infra_osc::{spawn_keepalive, OscDiscovery, OscMixer, KEEPALIVE_INTERVAL};

use crate::dto::{HeardDto, MetersDto, MixerEventDto};
use crate::hub::{Hub, HubMessage, BULK, DESKTOP, LINKED, MESA};
use crate::server::{Assets, Book, MixerSource, Server};
use crate::{FEEDBACK_EVENT, METERS_EVENT, MIXER_EVENT};

/// El registro de cambios (spec 086). Dura mas que la conexion con la mesa.
#[derive(Clone, Default)]
pub struct SharedJournal(Arc<StdMutex<Journal>>);

impl SharedJournal {
    pub fn lock(&self) -> MutexGuard<'_, Journal> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Apunta ahora algo que hace quien usa la app.
    pub fn note(&self, touched: Touched) {
        self.lock().note(now(), Author::App, touched);
    }
}

/// Milisegundos desde 1970.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| u64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

/// La sesion en curso. La comparten los comandos y el servidor de musicos.
#[derive(Clone, Default)]
pub struct SessionSlot(Arc<Mutex<Option<Arc<Session>>>>);

impl SessionSlot {
    pub async fn get(&self) -> Option<Arc<Session>> {
        self.0.lock().await.clone()
    }
}

impl MixerSource for SessionSlot {
    type Mixer = OscMixer;

    async fn current(&self) -> Option<Arc<OscMixer>> {
        self.get().await.map(|s| Arc::clone(&s.mixer))
    }
}

/// La interfaz que lleva la app dentro, para servirla a los moviles.
pub struct AppAssets(pub AppHandle);

impl Assets for AppAssets {
    fn get(&self, path: &str) -> Option<(Vec<u8>, String)> {
        self.0
            .asset_resolver()
            .get(path.to_owned())
            .map(|asset| (asset.bytes, asset.mime_type))
    }
}

pub struct AppState {
    pub discover: DiscoverMixers<OscDiscovery>,
    pub find: FindMixer<OscDiscovery>,
    /// El mismo adaptador que usan `discover` y `find`: recuerda por que interfaz
    /// respondio cada mezclador (spec 001, RF-10).
    discovery: Arc<OscDiscovery>,
    pub slot: SessionSlot,
    pub hub: Hub,
    pub book: Arc<Book>,
    /// Escuchas enlazadas (spec 060). Duran mas que la conexion con la mesa.
    pub links: Arc<Links>,
    /// Grupos de canales (spec 061). Tambien duran mas que la conexion.
    pub groups: Arc<Groups>,
    pub journal: SharedJournal,
    /// El servidor de musicos, si esta encendido (spec 076).
    pub server: Mutex<Option<Server>>,
}

impl AppState {
    pub fn new() -> Self {
        let discovery = Arc::new(OscDiscovery::broadcast());
        Self {
            discover: DiscoverMixers::new(Arc::clone(&discovery)),
            find: FindMixer::new(Arc::clone(&discovery)),
            discovery,
            slot: SessionSlot::default(),
            hub: Hub::new(),
            book: Arc::new(Book::default()),
            links: Arc::new(Links::default()),
            groups: Arc::new(Groups::default()),
            journal: SharedJournal::default(),
            server: Mutex::new(None),
        }
    }

    /// IP local por la que conviene hablar con el mezclador `ip`.
    pub fn local_addr_for(&self, ip: IpAddr) -> Option<IpAddr> {
        self.discovery.local_addr_for(ip)
    }

    /// Sesion activa. Se clona el `Arc` y se suelta el lock enseguida para
    /// no bloquear otros comandos mientras se habla con la mesa.
    pub async fn session(&self) -> Result<Arc<Session>, String> {
        self.slot
            .get()
            .await
            .ok_or_else(|| "no hay ningun mezclador conectado".to_owned())
    }

    /// Sustituye la sesion. La anterior se cierra al soltar su ultimo `Arc`.
    pub async fn replace_session(&self, session: Option<Session>) {
        *self.slot.0.lock().await = session.map(Arc::new);
        self.hub.reload();
    }
}

/// Lo que se da a la mesa para aplicar una escena antes de releerla. Sin medir.
const SCENE_SETTLE: Duration = Duration::from_millis(300);

/// El puerto tal y como escribe la ventana de la app.
type Desk = Observed<OscMixer>;

/// Conexion activa con un mezclador.
pub struct Session {
    /// Sin envolver: cada movil pone su propio origen.
    pub mixer: Arc<OscMixer>,
    pub ip: IpAddr,
    /// Faders y envios pasan por aqui, de uno en uno: con enlaces cada
    /// escritura lee antes, y si se cruzan se descuadran (spec 060).
    pub technician: Mutex<GroupedMix<Desk>>,
    pub toggle_mute: ToggleMute<Desk>,
    pub get_strips: GetStrips<Desk>,
    pub set_name: SetChannelName<Desk>,
    pub set_color: SetChannelColor<Desk>,
    pub set_gain: SetGain<Desk>,
    /// La ganancia con GainAssist (spec 059).
    pub assisted_gain: AssistedGain<Desk>,
    pub macros: Macros<Desk>,
    pub surround: Surround<Desk>,
    pub set_phantom: SetPhantom<Desk>,
    pub set_solo: SetSolo<Desk>,
    pub clear_solos: ClearSolos<Desk>,
    pub get_sends: GetSends<Desk>,
    pub set_send_tap: SetSendTap<Desk>,
    pub fx_sends: FxSends<Desk>,
    pub inserts: Inserts<Desk>,
    pub stereo_link: SetStereoLink<Desk>,
    pub get_routes: GetRoutes<Desk>,
    pub set_route: SetRoute<Desk>,
    pub fx_rack: FxRack<Desk>,
    /// La escucha tal y como la toca este equipo en modo bloqueado (spec 100).
    pub mix: MusicianMix<Desk>,
    pub watch_meters: WatchMeters<OscMixer>,
    pub analyze_strip: AnalyzeStrip<OscMixer>,
    pub feedback_watch: Arc<FeedbackWatch<OscMixer>>,
    pub feedback_cut: FeedbackCut<Desk>,
    pub room: RoomEq<Desk>,
    pub get_params: GetParams<Desk>,
    pub set_param: SetParam<Desk>,
    pub get_snapshots: GetSnapshots<Desk>,
    pub get_recall_scope: GetRecallScope<Desk>,
    pub set_recall_scope: SetRecallScope<Desk>,
    pub get_current_snapshot: GetCurrentSnapshot<Desk>,
    pub load_snapshot: LoadSnapshot<Desk>,
    pub save_snapshot: SaveSnapshot<Desk>,
    pub rename_snapshot: RenameSnapshot<Desk>,
    pub delete_snapshot: DeleteSnapshot<Desk>,
    pub read_desk: ReadDesk<Desk>,
    pub apply_desk: ApplyDesk<Desk>,
    pub compare_desk: CompareDesk<Desk>,
    tasks: [JoinHandle<()>; 6],
}

impl Session {
    /// Conecta y arranca keepalive (`/xremote`) y reenvio de eventos.
    /// Debe llamarse desde un comando async (runtime tokio de Tauri).
    pub async fn connect(
        app: AppHandle,
        addr: SocketAddr,
        local: Option<IpAddr>,
        hub: &Hub,
        links: &Arc<Links>,
        groups: &Arc<Groups>,
        journal: &SharedJournal,
    ) -> Result<Self, AppError> {
        let mixer = Arc::new(OscMixer::connect_from(addr, local).await?);
        let desk = hub.observe(Arc::clone(&mixer), DESKTOP);
        // Las escrituras en bloque se apuntan como una sola linea.
        let bulk = hub.observe(Arc::clone(&mixer), BULK);
        // Lo que cambia solo no es de quien usa la app: la ventana tambien lo pinta.
        let follow = hub.observe(Arc::clone(&mixer), LINKED);
        let log = tokio::spawn(record_changes(
            hub.clone(),
            hub.subscribe(),
            journal.clone(),
        ));
        // La ventana se suscribe antes de que se empiece a leer la mesa.
        let window = tokio::spawn(forward_to_window(app.clone(), hub.subscribe()));
        let keepalive = spawn_keepalive(Arc::clone(&mixer), KEEPALIVE_INTERVAL);
        let events = tokio::spawn(forward_events(
            NextMixerEvent::new(Arc::clone(&mixer)),
            hub.clone(),
        ));
        let feedback_watch = Arc::new(FeedbackWatch::new(Arc::clone(&mixer)));
        let meters = tokio::spawn(forward_meters(
            app,
            NextMeters::new(Arc::clone(&mixer)),
            Arc::clone(&feedback_watch),
        ));
        let scenes = tokio::spawn(reload_after_scene(hub.clone()));
        Ok(Self {
            watch_meters: WatchMeters::new(Arc::clone(&mixer)),
            analyze_strip: AnalyzeStrip::new(Arc::clone(&mixer)),
            feedback_watch,
            // Puede cortar sola: la ventana tiene que enterarse.
            feedback_cut: FeedbackCut::new(Arc::clone(&follow)),
            room: RoomEq::new(Arc::clone(&follow)),
            mixer: Arc::clone(&mixer),
            ip: addr.ip(),
            macros: Macros::new(
                TechnicianMix::new(Arc::clone(&follow), Arc::clone(&follow), Arc::clone(links)),
                Arc::clone(&follow),
            ),
            technician: Mutex::new(GroupedMix::new(
                TechnicianMix::new(Arc::clone(&desk), Arc::clone(&follow), Arc::clone(links)),
                TechnicianMix::new(Arc::clone(&follow), Arc::clone(&follow), Arc::clone(links)),
                Arc::clone(&desk),
                Arc::clone(&follow),
                Arc::clone(groups),
            )),
            toggle_mute: ToggleMute::new(Arc::clone(&desk)),
            set_name: SetChannelName::new(Arc::clone(&desk)),
            set_color: SetChannelColor::new(Arc::clone(&desk)),
            set_solo: SetSolo::new(Arc::clone(&desk)),
            clear_solos: ClearSolos::new(Arc::clone(&desk)),
            set_gain: SetGain::new(Arc::clone(&desk)),
            // Lo compensado tambien lo tiene que pintar la ventana.
            assisted_gain: AssistedGain::new(Arc::clone(&desk), follow),
            set_phantom: SetPhantom::new(Arc::clone(&desk)),
            get_sends: GetSends::new(Arc::clone(&desk)),
            surround: Surround::new(Arc::clone(&desk)),
            set_send_tap: SetSendTap::new(Arc::clone(&desk)),
            fx_sends: FxSends::new(Arc::clone(&desk)),
            inserts: Inserts::new(Arc::clone(&desk)),
            stereo_link: SetStereoLink::new(Arc::clone(&desk)),
            get_routes: GetRoutes::new(Arc::clone(&desk)),
            set_route: SetRoute::new(Arc::clone(&desk)),
            fx_rack: FxRack::new(Arc::clone(&desk)),
            mix: MusicianMix::new(Arc::clone(&desk)),
            get_params: GetParams::new(Arc::clone(&desk)),
            set_param: SetParam::new(Arc::clone(&desk)),
            get_snapshots: GetSnapshots::new(Arc::clone(&desk)),
            get_recall_scope: GetRecallScope::new(Arc::clone(&desk)),
            set_recall_scope: SetRecallScope::new(Arc::clone(&desk)),
            get_current_snapshot: GetCurrentSnapshot::new(Arc::clone(&desk)),
            load_snapshot: LoadSnapshot::new(Arc::clone(&desk)),
            save_snapshot: SaveSnapshot::new(Arc::clone(&desk)),
            rename_snapshot: RenameSnapshot::new(Arc::clone(&desk)),
            delete_snapshot: DeleteSnapshot::new(Arc::clone(&desk)),
            read_desk: ReadDesk::new(Arc::clone(&desk)),
            apply_desk: ApplyDesk::new(Arc::clone(&bulk)),
            compare_desk: CompareDesk::new(bulk),
            get_strips: GetStrips::new(desk),
            tasks: [keepalive, events, window, meters, scenes, log],
        })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
    }
}

/// Lo que notifica la mesa, para todos.
async fn forward_events(next: NextMixerEvent<OscMixer>, hub: Hub) {
    loop {
        match next.execute().await {
            Ok(event) => hub.publish(MESA, event),
            Err(AppError::Port(PortError::NotConnected)) => break,
            // Errores puntuales: pausa breve para no girar en vacio.
            Err(_) => tokio::time::sleep(Duration::from_millis(50)).await,
        }
    }
}

async fn forward_meters(
    app: AppHandle,
    next: NextMeters<OscMixer>,
    feedback: Arc<FeedbackWatch<OscMixer>>,
) {
    loop {
        match next.execute().await {
            Ok(frame) => {
                let _ = app.emit(METERS_EVENT, MetersDto::from(&frame));
                if let Some((channel, howls)) = feedback.hear(&frame) {
                    let _ = app.emit(FEEDBACK_EVENT, HeardDto::new(channel, &howls));
                }
            }
            Err(AppError::Port(PortError::NotConnected)) => break,
            Err(_) => tokio::time::sleep(Duration::from_millis(50)).await,
        }
    }
}

/// Una escena cambia la mesa entera y la mesa no cuenta cada valor: los moviles
/// tienen que releer (specs 043 y 076). La ventana lo hace por su cuenta.
async fn reload_after_scene(hub: Hub) {
    let mut changes = hub.subscribe();
    loop {
        match changes.recv().await {
            Ok(HubMessage::Change {
                event: MixerEvent::SnapshotChanged { .. },
                ..
            }) => {
                tokio::time::sleep(SCENE_SETTLE).await;
                hub.reload();
            }
            Ok(_) | Err(RecvError::Lagged(_)) => {}
            Err(RecvError::Closed) => break,
        }
    }
}

/// Todo lo que cambia, al registro (spec 086).
async fn record_changes(
    hub: Hub,
    mut changes: broadcast::Receiver<HubMessage>,
    journal: SharedJournal,
) {
    loop {
        match changes.recv().await {
            Ok(HubMessage::Change { origin, event }) => {
                if let Some(author) = hub.author(origin) {
                    journal.lock().event(now(), author, &event);
                }
            }
            Ok(HubMessage::Reload) | Err(RecvError::Lagged(_)) => {}
            Err(RecvError::Closed) => break,
        }
    }
}

/// Lo que llega de la mesa y de los moviles, a la ventana.
async fn forward_to_window(app: AppHandle, mut hub: broadcast::Receiver<HubMessage>) {
    loop {
        match hub.recv().await {
            Ok(HubMessage::Change { origin, event }) if origin != DESKTOP && origin != BULK => {
                // Si no hay ventana escuchando no es un error.
                let _ = app.emit(MIXER_EVENT, MixerEventDto::from_event(&event));
            }
            Ok(_) | Err(RecvError::Lagged(_)) => {}
            Err(RecvError::Closed) => break,
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
