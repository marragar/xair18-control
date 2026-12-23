//! Adaptador OSC sobre UDP para mezcladores Behringer X Air.
//!
//! Conocimiento del protocolo: `docs/knowledge/protocol/`. Todo lo que aqui
//! se asume y no este verificado con hardware real esta marcado `draft` alli.
//!
//! Requiere un runtime tokio activo (Tauri ya proporciona uno).

mod address;
mod codec;
mod discovery;
mod keepalive;
mod meters;
mod mixer;

use std::time::Duration;

pub use discovery::OscDiscovery;
pub use keepalive::spawn_keepalive;
pub use mixer::OscMixer;

/// Puerto UDP en el que escucha el X Air (el X32 usa 10023).
pub const XAIR_PORT: u16 = 10024;

/// Intervalo de renovacion de `/xremote`. El mezclador caduca la suscripcion
/// a los ~10 s, asi que renovamos con margen.
pub const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(8);

/// Tiempo maximo de espera de respuesta a una consulta.
pub const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_millis(500);

/// Tamano del buffer de recepcion UDP.
const RECV_BUFFER_SIZE: usize = 4096;

fn io_err(e: std::io::Error) -> xair_application::PortError {
    xair_application::PortError::Transport(e.to_string())
}
