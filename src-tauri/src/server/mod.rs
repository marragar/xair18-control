//! Spec 076: la app sirve su interfaz y la escucha de cada musico a los
//! moviles de la red local. Es un adaptador de entrada, como `commands.rs`.

mod addresses;
mod book;
mod client;
mod memory;
#[cfg(test)]
mod tests;

use std::future::Future;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::WebSocketUpgrade;
use axum::extract::State;
use axum::http::{header, HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use tokio::net::TcpListener;
use tokio::sync::{watch, Semaphore};
use tokio::task::JoinHandle;
use xair_application::MixerPort;

pub use addresses::local_addresses;
pub use book::{Book, DeviceInfo, Kind, Notice, Problem};

use crate::hub::{Hub, FIRST_CLIENT};

/// Puerto preferido; si esta ocupado se prueban los siguientes.
pub const PORT: u16 = 8080;
const PORT_TRIES: u16 = 10;
/// Moviles a la vez.
const MAX_CLIENTS: usize = 32;
/// Los mensajes del movil son ordenes cortas.
const MAX_MESSAGE: usize = 4096;
/// Cada cuanto se le manda un ping a cada movil.
const HEARTBEAT: Duration = Duration::from_secs(10);

/// La mesa a la que esta conectada la app, si lo esta.
pub trait MixerSource: Send + Sync + 'static {
    type Mixer: MixerPort + 'static;
    fn current(&self) -> impl Future<Output = Option<Arc<Self::Mixer>>> + Send;
}

/// Los ficheros de la interfaz.
pub trait Assets: Send + Sync + 'static {
    /// Contenido y tipo MIME.
    fn get(&self, path: &str) -> Option<(Vec<u8>, String)>;
}

struct Shared<S> {
    source: Arc<S>,
    assets: Box<dyn Assets>,
    hub: Hub,
    book: Arc<Book>,
    stop: watch::Sender<bool>,
    clients: Arc<Semaphore>,
    origin: AtomicU64,
    /// Cada cuanto se le pregunta a un movil si sigue ahi.
    heartbeat: Duration,
}

impl<S> Shared<S> {
    fn next_origin(&self) -> u64 {
        self.origin.fetch_add(1, Ordering::Relaxed)
    }
}

/// Servidor en marcha. Al soltarlo se para y echa a los moviles.
pub struct Server {
    port: u16,
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.stop.send(true);
        self.task.abort();
    }
}

async fn bind(first: u16) -> io::Result<TcpListener> {
    let mut last = io::Error::from(io::ErrorKind::AddrInUse);
    let last_port = first.saturating_add(PORT_TRIES - 1);
    for port in first..=last_port {
        match TcpListener::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, port))).await {
            Ok(listener) => return Ok(listener),
            Err(e) => last = e,
        }
    }
    Err(last)
}

impl Server {
    /// Escucha en todas las interfaces, desde el puerto `first`.
    pub async fn start<S: MixerSource>(
        first: u16,
        source: Arc<S>,
        assets: Box<dyn Assets>,
        hub: Hub,
        book: Arc<Book>,
    ) -> io::Result<Self> {
        Self::launch(first, source, assets, hub, book, HEARTBEAT).await
    }

    async fn launch<S: MixerSource>(
        first: u16,
        source: Arc<S>,
        assets: Box<dyn Assets>,
        hub: Hub,
        book: Arc<Book>,
        heartbeat: Duration,
    ) -> io::Result<Self> {
        let listener = bind(first).await?;
        let port = listener.local_addr()?.port();
        let stop = watch::Sender::new(false);
        let shared = Arc::new(Shared {
            source,
            assets,
            hub,
            book,
            stop: stop.clone(),
            clients: Arc::new(Semaphore::new(MAX_CLIENTS)),
            origin: AtomicU64::new(FIRST_CLIENT),
            heartbeat,
        });
        let router = Router::new()
            .route("/ws", get(upgrade::<S>))
            .fallback(file::<S>)
            .with_state(shared);
        let task = tokio::spawn(async move {
            // Solo falla si se cierra el socket de escucha.
            let _ = axum::serve(listener, router).await;
        });
        Ok(Self { port, stop, task })
    }

    pub fn port(&self) -> u16 {
        self.port
    }
}

/// Una pagina de otro sitio abierta en el movil no puede usar la conexion.
fn same_origin(headers: &HeaderMap) -> bool {
    let text = |name| headers.get(name).and_then(|v| v.to_str().ok());
    match (text(header::ORIGIN), text(header::HOST)) {
        (None, _) => true,
        (Some(origin), Some(host)) => origin.strip_prefix("http://") == Some(host),
        (Some(_), None) => false,
    }
}

async fn upgrade<S: MixerSource>(
    State(shared): State<Arc<Shared<S>>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    if !same_origin(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Ok(permit) = Arc::clone(&shared.clients).try_acquire_owned() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let agent = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok());
    let kind = Kind::from_user_agent(agent.unwrap_or_default());
    ws.max_message_size(MAX_MESSAGE)
        .max_frame_size(MAX_MESSAGE)
        .on_upgrade(move |socket| async move {
            client::serve(socket, shared, kind).await;
            drop(permit);
        })
}

/// La ruta pedida como nombre de fichero de la interfaz. Nada de `..` ni de
/// nombres raros: en desarrollo los ficheros se leen del disco.
fn asset_path(uri_path: &str) -> Option<&str> {
    let path = uri_path.strip_prefix('/')?;
    if path.is_empty() {
        return Some("index.html");
    }
    let plain = |part: &str| {
        !part.is_empty()
            && !part.starts_with('.')
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    };
    path.split('/').all(plain).then_some(path)
}

async fn file<S: MixerSource>(
    State(shared): State<Arc<Shared<S>>>,
    method: Method,
    uri: Uri,
) -> Response {
    if method != Method::GET && method != Method::HEAD {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }
    match asset_path(uri.path()).and_then(|path| shared.assets.get(path)) {
        Some((bytes, mime)) => (
            [
                (header::CONTENT_TYPE, mime),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
                (header::REFERRER_POLICY, "no-referrer".to_owned()),
                (header::CACHE_CONTROL, "no-cache".to_owned()),
            ],
            bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
