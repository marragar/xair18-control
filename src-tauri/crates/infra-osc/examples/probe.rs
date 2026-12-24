//! Sonda de SOLO LECTURA contra un mezclador real:
//! descubre, conecta por la interfaz que respondio, lee fader/mute de las
//! entradas y escucha cambios durante unos segundos (mueve un fader desde
//! otro dispositivo para verlos).
//!
//! `cargo run -p xair-infra-osc --example probe -- [segundos]`
#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used)]

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use xair_application::{DiscoveryPort, MixerEvent, MixerPort};
use xair_domain::{ChannelId, INPUT_CHANNELS};
use xair_infra_osc::{spawn_keepalive, OscDiscovery, OscMixer, KEEPALIVE_INTERVAL, XAIR_PORT};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let listen_secs: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(15);

    let discovery = OscDiscovery::broadcast();
    let found = discovery.discover(Duration::from_secs(2)).await.unwrap();
    println!("encontrados: {}", found.len());
    let Some(info) = found.first() else { return };
    let local = discovery.local_addr_for(info.ip());
    println!("{info} (via {local:?})");

    let mixer = Arc::new(
        OscMixer::connect_from(SocketAddr::new(info.ip(), XAIR_PORT), local)
            .await
            .unwrap(),
    );

    for n in 1..=INPUT_CHANNELS {
        let ch = ChannelId::input(n).unwrap();
        let fader = mixer.get_fader(ch).await;
        let mute = mixer.get_mute(ch).await;
        match (fader, mute) {
            (Ok(f), Ok(m)) => println!(
                "{ch}: fader {:.4} = {:.1} dB, muted {}",
                f.value(),
                f.to_db(),
                m.is_muted()
            ),
            (f, m) => println!("{ch}: ERROR fader {f:?} mute {m:?}"),
        }
    }

    let keepalive = spawn_keepalive(Arc::clone(&mixer), KEEPALIVE_INTERVAL);
    println!("escuchando cambios {listen_secs} s...");
    let listen = async {
        loop {
            match mixer.next_event().await {
                Ok(MixerEvent::FaderChanged { channel, fader }) => {
                    println!("EVENTO {channel} fader {:.1} dB", fader.to_db());
                }
                Ok(MixerEvent::MuteChanged { channel, mute }) => {
                    println!("EVENTO {channel} muted {}", mute.is_muted());
                }
                Ok(other) => println!("EVENTO {other:?}"),
                Err(e) => println!("EVENTO error {e}"),
            }
        }
    };
    let _ = tokio::time::timeout(Duration::from_secs(listen_secs), listen).await;
    keepalive.abort();
}
