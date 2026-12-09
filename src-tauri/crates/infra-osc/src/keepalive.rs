//! Renovacion periodica de la suscripcion (`/xremote`).
//! Ver `docs/knowledge/protocol/keepalive.md`.

use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinHandle;
use xair_application::MixerPort;

/// Lanza una tarea que llama a `keepalive` cada `every` (usar
/// [`crate::KEEPALIVE_INTERVAL`]). La primera llamada es inmediata. Los
/// errores se ignoran: el siguiente tick reintenta. Abortar el `JoinHandle`
/// para parar.
pub fn spawn_keepalive<P>(port: Arc<P>, every: Duration) -> JoinHandle<()>
where
    P: MixerPort + 'static,
{
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(every);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            let _ = port.keepalive().await;
        }
    })
}
