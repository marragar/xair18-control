//! Reparto de cambios entre quienes miran la mesa a la vez: el escritorio y
//! los moviles de los musicos (spec 076). Cada uno recibe lo de la mesa y lo
//! que cambian los demas, no lo suyo.

use std::sync::Arc;

use tokio::sync::broadcast;
use xair_application::{MixerEvent, MixerPort, Observed};

/// Origen de lo que notifica la propia mesa.
pub const MESA: u64 = 0;
/// Origen de lo que se cambia en la ventana de la app.
pub const DESKTOP: u64 = 1;
/// Los moviles se numeran a partir de aqui.
pub const FIRST_CLIENT: u64 = 2;

const CAPACITY: usize = 1024;

#[derive(Debug, Clone)]
pub enum HubMessage {
    Change {
        origin: u64,
        event: MixerEvent,
    },
    /// Ha cambiado la conexion o los permisos: hay que volver a leer.
    Reload,
}

#[derive(Debug, Clone)]
pub struct Hub(broadcast::Sender<HubMessage>);

impl Hub {
    pub fn new() -> Self {
        Self(broadcast::channel(CAPACITY).0)
    }

    pub fn publish(&self, origin: u64, event: MixerEvent) {
        // Sin nadie escuchando no es un error.
        let _ = self.0.send(HubMessage::Change { origin, event });
    }

    pub fn reload(&self) {
        let _ = self.0.send(HubMessage::Reload);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<HubMessage> {
        self.0.subscribe()
    }

    /// El puerto `mixer` visto por `origin`: lo que escriba llega a los demas.
    pub fn observe<M: MixerPort>(&self, mixer: Arc<M>, origin: u64) -> Arc<Observed<M>> {
        let hub = self.clone();
        Arc::new(Observed::new(mixer, move |event| {
            hub.publish(origin, event);
        }))
    }
}

impl Default for Hub {
    fn default() -> Self {
        Self::new()
    }
}
