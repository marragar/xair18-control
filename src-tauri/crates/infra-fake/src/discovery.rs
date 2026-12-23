use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use xair_application::{DiscoveryPort, PortError};
use xair_domain::MixerInfo;

/// Mezclador de ejemplo para desarrollo sin hardware.
pub fn sample_mixer() -> MixerInfo {
    MixerInfo::new(
        IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50)),
        "XR18-FAKE",
        "XR18",
        "1.17",
    )
}

/// Descubrimiento que devuelve una lista fija. Ignora el timeout.
#[derive(Debug, Default)]
pub struct FakeDiscovery {
    mixers: Vec<MixerInfo>,
    offline: AtomicBool,
}

impl FakeDiscovery {
    pub fn new(mixers: Vec<MixerInfo>) -> Self {
        Self {
            mixers,
            offline: AtomicBool::new(false),
        }
    }

    /// Un unico mezclador de ejemplo ([`sample_mixer`]).
    pub fn with_sample() -> Self {
        Self::new(vec![sample_mixer()])
    }

    /// Simula un fallo de red: `discover` devolvera `NotConnected`.
    pub fn set_offline(&self, offline: bool) {
        self.offline.store(offline, Ordering::SeqCst);
    }
}

impl DiscoveryPort for FakeDiscovery {
    async fn discover(&self, _timeout: Duration) -> Result<Vec<MixerInfo>, PortError> {
        if self.offline.load(Ordering::SeqCst) {
            return Err(PortError::NotConnected);
        }
        Ok(self.mixers.clone())
    }

    async fn probe(&self, ip: IpAddr, timeout: Duration) -> Result<Option<MixerInfo>, PortError> {
        let mixers = self.discover(timeout).await?;
        Ok(mixers.into_iter().find(|m| m.ip() == ip))
    }
}
