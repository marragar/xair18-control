//! Reparto de cambios entre quienes miran la mesa a la vez: el escritorio y
//! los moviles de los musicos (spec 076). Cada uno recibe lo de la mesa y lo
//! que cambian los demas, no lo suyo.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::broadcast;
use xair_application::{Author, MixerEvent, MixerPort, Observed};
use xair_domain::BusId;

/// Origen de lo que notifica la propia mesa.
pub const MESA: u64 = 0;
/// Origen de lo que se cambia en la ventana de la app.
pub const DESKTOP: u64 = 1;
/// Lo que la app cambia sola al seguir a otro cambio (escuchas enlazadas).
pub const LINKED: u64 = 2;
/// Lo que escribe al poner una copia o volver a la escena: la ventana relee.
pub const BULK: u64 = 3;
/// Los moviles se numeran a partir de aqui.
pub const FIRST_CLIENT: u64 = 4;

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
pub struct Hub {
    changes: broadcast::Sender<HubMessage>,
    /// La escucha de cada movil, para saber de quien es cada cambio (spec 086).
    phones: Arc<Mutex<HashMap<u64, BusId>>>,
}

impl Hub {
    pub fn new() -> Self {
        Self {
            changes: broadcast::channel(CAPACITY).0,
            phones: Arc::default(),
        }
    }

    pub fn publish(&self, origin: u64, event: MixerEvent) {
        // Sin nadie escuchando no es un error.
        let _ = self.changes.send(HubMessage::Change { origin, event });
    }

    pub fn reload(&self) {
        let _ = self.changes.send(HubMessage::Reload);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<HubMessage> {
        self.changes.subscribe()
    }

    /// El movil `origin` lleva la escucha del `bus`.
    pub fn register(&self, origin: u64, bus: BusId) {
        self.phones().insert(origin, bus);
    }

    /// De quien es lo que llega de `origin`. `None` para lo que la app hace sola.
    pub fn author(&self, origin: u64) -> Option<Author> {
        match origin {
            MESA => Some(Author::Other),
            DESKTOP => Some(Author::App),
            LINKED | BULK => None,
            phone => self.phones().get(&phone).copied().map(Author::Phone),
        }
    }

    fn phones(&self) -> MutexGuard<'_, HashMap<u64, BusId>> {
        self.phones.lock().unwrap_or_else(PoisonError::into_inner)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_origin_has_its_author() {
        let hub = Hub::new();
        let bus = BusId::new(3).ok();
        if let Some(bus) = bus {
            hub.register(FIRST_CLIENT, bus);
        }
        assert_eq!(hub.author(MESA), Some(Author::Other));
        assert_eq!(hub.author(DESKTOP), Some(Author::App));
        assert_eq!(hub.author(FIRST_CLIENT), bus.map(Author::Phone));
        assert_eq!(hub.author(FIRST_CLIENT + 1), None);
        // Lo que la app hace sola no es de nadie.
        assert_eq!((hub.author(LINKED), hub.author(BULK)), (None, None));
    }
}
