//! Suscripcion a medidores (`/meters`) y descifrado de sus bloques.
//! Ver `docs/knowledge/protocol/meters.md`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use rosc::OscType;
use tokio::net::UdpSocket;
use tokio::time::Instant;
use xair_application::PortError;
use xair_domain::{MeterBlock, MeterFrame, MeterLevel};

use crate::{codec, io_err, KEEPALIVE_INTERVAL};

/// Si un bloque pedido no llega en este tiempo, se vuelve a pedir: puede
/// haberse perdido el paquete o caducado antes de lo que creemos.
const SILENCE: Duration = Duration::from_secs(1);
const CHECK_INTERVAL: Duration = Duration::from_millis(250);
/// Pausa tras cada peticion: la mesa descarta los mensajes en rafaga.
const GAP: Duration = Duration::from_millis(30);

const fn address(block: MeterBlock) -> &'static str {
    match block {
        MeterBlock::Strips => "/meters/1",
        MeterBlock::Inputs => "/meters/2",
        MeterBlock::Outputs => "/meters/5",
        MeterBlock::Effects => "/meters/3",
        MeterBlock::Dynamics => "/meters/6",
        MeterBlock::Rta => "/meters/4",
    }
}

/// Si el datagrama es un bloque de medidores, cual y su contenido.
///
/// Se lee a mano porque rosc 0.10 rechaza los blobs cuyo tamano es multiplo de 4
/// (espera un relleno que no hay), y `/meters/1` mide 84 bytes.
pub(crate) fn split_datagram(bytes: &[u8]) -> Option<(MeterBlock, &[u8])> {
    const HEAD: usize = 12; // "/meters/N" con su relleno.
    const TAGS: &[u8] = b",b\0\0";
    let block = MeterBlock::ALL.into_iter().find(|b| {
        let addr = address(*b).as_bytes();
        bytes.starts_with(addr) && bytes.get(addr.len()) == Some(&0)
    })?;
    let rest = bytes.get(HEAD..)?.strip_prefix(TAGS)?;
    let size: [u8; 4] = rest.get(..4)?.try_into().ok()?;
    let size = usize::try_from(u32::from_be_bytes(size)).ok()?;
    Some((block, rest[4..].get(..size)?))
}

pub(crate) async fn subscribe(socket: &UdpSocket, block: MeterBlock) -> Result<(), PortError> {
    let bytes = codec::encode("/meters", vec![OscType::String(address(block).to_owned())])?;
    socket.send(&bytes).await.map_err(io_err)?;
    tokio::time::sleep(GAP).await;
    Ok(())
}

/// Un bloque es un entero de tamano (4 bytes) y los valores `int16`.
pub(crate) fn parse(block: MeterBlock, bytes: &[u8]) -> Option<MeterFrame> {
    let size: [u8; 4] = bytes.get(..4)?.try_into().ok()?;
    let values = &bytes[4..];
    // El tamano es un numero pequeno: leido en el orden equivocado sale enorme.
    // Asi no hay que saber de antemano en que orden escribe la mesa.
    let little = u32::from_le_bytes(size) <= u32::from_be_bytes(size);
    let levels: Vec<MeterLevel> = values
        .chunks_exact(2)
        .map(|b| {
            let pair = [b[0], b[1]];
            MeterLevel::from_raw(if little {
                i16::from_le_bytes(pair)
            } else {
                i16::from_be_bytes(pair)
            })
        })
        .collect();
    MeterFrame::new(block, &levels)
}

#[derive(Debug, Clone, Copy)]
struct Subscription {
    /// Ultima vez que se pidio.
    asked: Instant,
    /// Ultima vez que se pidio o llego.
    alive: Instant,
}

/// Bloques que se quieren recibir.
#[derive(Debug, Default)]
pub(crate) struct Subscriptions {
    wanted: Mutex<HashMap<MeterBlock, Subscription>>,
}

impl Subscriptions {
    fn lock(&self) -> MutexGuard<'_, HashMap<MeterBlock, Subscription>> {
        self.wanted.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Cambia los bloques que se quieren. Devuelve los nuevos: hay que pedirlos.
    pub(crate) fn replace(&self, blocks: &[MeterBlock]) -> Vec<MeterBlock> {
        let now = Instant::now();
        let mut wanted = self.lock();
        wanted.retain(|block, _| blocks.contains(block));
        let new: Vec<_> = blocks
            .iter()
            .copied()
            .filter(|b| !wanted.contains_key(b))
            .collect();
        for block in &new {
            let asked = Subscription {
                asked: now,
                alive: now,
            };
            wanted.insert(*block, asked);
        }
        new
    }

    /// Apunta que ha llegado un bloque. `false` si no se queria.
    pub(crate) fn received(&self, block: MeterBlock) -> bool {
        match self.lock().get_mut(&block) {
            Some(subscription) => {
                subscription.alive = Instant::now();
                true
            }
            None => false,
        }
    }

    /// Los que toca volver a pedir ahora; los da por pedidos.
    fn due(&self) -> Vec<MeterBlock> {
        let now = Instant::now();
        let mut out = Vec::new();
        for (block, subscription) in self.lock().iter_mut() {
            if now - subscription.asked >= KEEPALIVE_INTERVAL || now - subscription.alive >= SILENCE
            {
                subscription.asked = now;
                subscription.alive = now;
                out.push(*block);
            }
        }
        out
    }
}

pub(crate) async fn renew_loop(socket: Arc<UdpSocket>, subscriptions: Arc<Subscriptions>) {
    let mut ticker = tokio::time::interval(CHECK_INTERVAL);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        ticker.tick().await;
        for block in subscriptions.due() {
            // Si falla, se reintenta pasado `SILENCE`.
            let _ = subscribe(&socket, block).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use xair_domain::{ChannelId, MeterPoint};

    use super::*;

    fn blob(size: [u8; 4], value: impl Fn(i16) -> [u8; 2]) -> Vec<u8> {
        let mut bytes = size.to_vec();
        // El valor n es -n dB.
        for n in 0..40 {
            bytes.extend(value(n * -256));
        }
        bytes
    }

    #[test]
    fn reads_both_byte_orders() {
        let little = blob(40_u32.to_le_bytes(), i16::to_le_bytes);
        let big = blob(40_u32.to_be_bytes(), i16::to_be_bytes);
        for bytes in [little, big] {
            let frame = parse(MeterBlock::Strips, &bytes).unwrap();
            let ch3 = &frame.readings[2];
            assert_eq!(ch3.point, MeterPoint::Strip(ChannelId::input(3).unwrap()));
            assert_eq!(ch3.levels[0].db(), -2.0);
        }
    }

    #[test]
    fn malformed_blocks_are_ignored() {
        let bytes = blob(40_u32.to_le_bytes(), i16::to_le_bytes);
        assert_eq!(parse(MeterBlock::Strips, &bytes[..50]), None);
        assert_eq!(parse(MeterBlock::Strips, &[1, 2]), None);
    }

    #[test]
    fn splits_what_rosc_encodes() {
        let encode = |addr: &str, bytes: &[u8]| {
            codec::encode(addr, vec![OscType::Blob(bytes.to_vec())]).unwrap()
        };
        // Con y sin relleno al final.
        for size in [84, 82, 0] {
            let content = vec![7; size];
            assert_eq!(
                split_datagram(&encode("/meters/1", &content)),
                Some((MeterBlock::Strips, content.as_slice()))
            );
        }
        assert_eq!(split_datagram(&encode("/meters/10", &[0; 4])), None);
        assert_eq!(split_datagram(&encode("/ch/01/x", &[0; 4])), None);
        let whole = encode("/meters/1", &[0; 84]);
        for cut in 0..whole.len() {
            assert_eq!(split_datagram(&whole[..cut]), None);
        }
    }

    #[tokio::test(start_paused = true)]
    async fn asks_again_after_silence_or_before_expiring() {
        let subscriptions = Subscriptions::default();
        let block = MeterBlock::Strips;
        assert_eq!(subscriptions.replace(&[block]), [block]);
        assert_eq!(subscriptions.replace(&[block]), []);
        assert_eq!(subscriptions.due(), []);

        tokio::time::advance(SILENCE).await;
        assert_eq!(subscriptions.due(), [block]);

        // Llegando sin parar solo se renueva a los 8 s.
        let mut asked_after = 0;
        while subscriptions.due().is_empty() {
            tokio::time::advance(Duration::from_millis(500)).await;
            assert!(subscriptions.received(block));
            asked_after += 1;
        }
        assert_eq!(asked_after, 16);

        subscriptions.replace(&[]);
        tokio::time::advance(SILENCE).await;
        assert_eq!(subscriptions.due(), []);
        assert!(!subscriptions.received(block));
    }
}
