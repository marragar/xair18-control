//! Descubrimiento por broadcast de `/xinfo`.
//! Ver `docs/knowledge/protocol/discovery.md` y spec 001 (RF-10).
//!
//! En Windows un broadcast desde un socket sin ligar sale solo por la
//! interfaz de menor metrica. Por eso se envia desde un socket ligado a cada
//! interfaz IPv4 y se recuerda por cual respondio cada mezclador, para que
//! [`crate::OscMixer::connect_from`] hable con el por esa misma interfaz.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::net::UdpSocket;
use tokio::task::JoinSet;
use tokio::time::Instant;
use xair_application::{DiscoveryPort, PortError};
use xair_domain::MixerInfo;

use crate::{codec, io_err, RECV_BUFFER_SIZE, XAIR_PORT};

#[derive(Debug, Clone)]
enum Mode {
    /// Broadcast limitado desde cada interfaz IPv4 no loopback.
    AllInterfaces,
    /// Un unico destino desde un socket sin ligar (tests, IP conocida).
    Target(SocketAddr),
}

#[derive(Debug, Clone)]
pub struct OscDiscovery {
    mode: Mode,
    /// IP del mezclador -> IP local por la que respondio.
    routes: Arc<Mutex<HashMap<IpAddr, IpAddr>>>,
}

impl OscDiscovery {
    /// `/xinfo` a `255.255.255.255:10024` desde cada interfaz IPv4.
    pub fn broadcast() -> Self {
        Self::new(Mode::AllInterfaces)
    }

    /// Destino concreto: broadcast de subred, una IP unicast conocida o un
    /// servidor de test en loopback.
    pub fn with_target(target: SocketAddr) -> Self {
        Self::new(Mode::Target(target))
    }

    fn new(mode: Mode) -> Self {
        Self {
            mode,
            routes: Arc::default(),
        }
    }

    /// Interfaz local por la que respondio `mixer` en la ultima busqueda.
    pub fn local_addr_for(&self, mixer: IpAddr) -> Option<IpAddr> {
        self.routes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&mixer)
            .copied()
    }

    /// (IP local a la que ligar, destino) por cada sonda a lanzar.
    fn probes(&self) -> Vec<(IpAddr, SocketAddr)> {
        match self.mode {
            Mode::Target(target) => vec![(IpAddr::V4(Ipv4Addr::UNSPECIFIED), target)],
            Mode::AllInterfaces => {
                let broadcast = SocketAddr::from((Ipv4Addr::BROADCAST, XAIR_PORT));
                let mut locals: Vec<IpAddr> = if_addrs::get_if_addrs()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|i| !i.is_loopback())
                    .map(|i| i.ip())
                    .filter(IpAddr::is_ipv4)
                    .collect();
                locals.sort_unstable();
                locals.dedup();
                if locals.is_empty() {
                    locals.push(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
                }
                locals.into_iter().map(|l| (l, broadcast)).collect()
            }
        }
    }
}

impl Default for OscDiscovery {
    fn default() -> Self {
        Self::broadcast()
    }
}

impl DiscoveryPort for OscDiscovery {
    async fn discover(&self, timeout: Duration) -> Result<Vec<MixerInfo>, PortError> {
        let mut tasks = JoinSet::new();
        for (local, target) in self.probes() {
            tasks.spawn(probe(local, target, timeout));
        }

        let mut found: Vec<MixerInfo> = Vec::new();
        let mut routes: HashMap<IpAddr, IpAddr> = HashMap::new();
        let mut first_error: Option<PortError> = None;
        let mut any_ok = false;

        while let Some(joined) = tasks.join_next().await {
            match joined {
                Ok(Ok(replies)) => {
                    any_ok = true;
                    for (info, local) in replies {
                        if !found.iter().any(|m| m.ip() == info.ip()) {
                            routes.insert(info.ip(), local);
                            found.push(info);
                        }
                    }
                }
                Ok(Err(e)) => {
                    first_error.get_or_insert(e);
                }
                Err(join) => {
                    first_error.get_or_insert(PortError::Transport(join.to_string()));
                }
            }
        }

        // Solo es error si TODAS las interfaces fallaron (p. ej. sin red).
        if !any_ok {
            if let Some(e) = first_error {
                return Err(e);
            }
        }

        *self.routes.lock().unwrap_or_else(PoisonError::into_inner) = routes;
        Ok(found)
    }
}

/// Envia `/xinfo` desde `local` a `target` y recoge respuestas hasta
/// `timeout`. Devuelve cada mezclador con la IP local que lo encontro.
async fn probe(
    local: IpAddr,
    target: SocketAddr,
    timeout: Duration,
) -> Result<Vec<(MixerInfo, IpAddr)>, PortError> {
    let socket = UdpSocket::bind(SocketAddr::new(local, 0))
        .await
        .map_err(io_err)?;
    socket.set_broadcast(true).map_err(io_err)?;

    let query = codec::encode("/xinfo", vec![])?;
    socket.send_to(&query, target).await.map_err(io_err)?;

    let deadline = Instant::now() + timeout;
    let mut found = Vec::new();
    let mut buf = vec![0_u8; RECV_BUFFER_SIZE];

    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        match tokio::time::timeout(remaining, socket.recv_from(&mut buf)).await {
            // Se acabo el tiempo de busqueda.
            Err(_elapsed) => break,
            // Errores puntuales (p. ej. ConnectionReset en Windows por ICMP):
            // se ignoran y se sigue escuchando.
            Ok(Err(_io)) => continue,
            Ok(Ok((len, from))) => {
                let messages = codec::decode(&buf[..len]).unwrap_or_default();
                for msg in &messages {
                    if let Some(info) = codec::parse_xinfo(msg, from.ip()) {
                        found.push((info, local));
                    }
                }
            }
        }
    }
    Ok(found)
}
