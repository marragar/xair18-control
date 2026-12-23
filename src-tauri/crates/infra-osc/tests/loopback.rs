//! Tests contra un "mezclador" falso en loopback (sin hardware).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::time::Duration;

use rosc::{OscMessage, OscPacket, OscType};
use tokio::net::UdpSocket;
use xair_application::{DiscoveryPort, MixerEvent, MixerPort};
use xair_domain::{ChannelId, Fader};
use xair_infra_osc::{OscDiscovery, OscMixer};

/// Responde una vez al primer mensaje recibido con `reply_args`.
async fn spawn_responder(reply_args: Vec<OscType>) -> std::net::SocketAddr {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let addr = socket.local_addr().unwrap();
    tokio::spawn(async move {
        let mut buf = [0_u8; 1024];
        let (len, from) = socket.recv_from(&mut buf).await.unwrap();
        let (_, packet) = rosc::decoder::decode_udp(&buf[..len]).unwrap();
        let OscPacket::Message(query) = packet else {
            panic!("expected a message");
        };
        let reply = OscPacket::Message(OscMessage {
            addr: query.addr,
            args: reply_args,
        });
        let bytes = rosc::encoder::encode(&reply).unwrap();
        socket.send_to(&bytes, from).await.unwrap();
    });
    addr
}

#[tokio::test]
async fn get_fader_queries_and_parses_reply() {
    let addr = spawn_responder(vec![OscType::Float(0.75)]).await;
    let mixer = OscMixer::connect(addr).await.unwrap();

    let fader = mixer.get_fader(ChannelId::input(1).unwrap()).await.unwrap();

    assert_eq!(fader, Fader::UNITY);
}

#[tokio::test]
async fn discovery_parses_xinfo_reply() {
    let addr = spawn_responder(vec![
        OscType::String("127.0.0.1".into()),
        OscType::String("XR18-TEST".into()),
        OscType::String("XR18".into()),
        OscType::String("1.17".into()),
    ])
    .await;

    let found = OscDiscovery::with_target(addr)
        .discover(Duration::from_millis(300))
        .await
        .unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name(), "XR18-TEST");
    assert_eq!(found[0].model(), "XR18");
}

#[tokio::test]
async fn discovery_remembers_local_interface_per_mixer() {
    let addr = spawn_responder(vec![
        OscType::String("127.0.0.1".into()),
        OscType::String("XR18-TEST".into()),
        OscType::String("XR18".into()),
        OscType::String("1.17".into()),
    ])
    .await;
    let discovery = OscDiscovery::with_target(addr);

    discovery
        .discover(Duration::from_millis(300))
        .await
        .unwrap();

    // En modo Target se envia desde un socket sin ligar.
    assert_eq!(
        discovery.local_addr_for(addr.ip()),
        Some(std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED))
    );
}

#[tokio::test]
async fn connect_from_binds_to_given_local_ip() {
    let addr = spawn_responder(vec![OscType::Float(0.75)]).await;
    let mixer = OscMixer::connect_from(addr, Some(addr.ip())).await.unwrap();

    let fader = mixer.get_fader(ChannelId::input(1).unwrap()).await.unwrap();

    assert_eq!(fader, Fader::UNITY);
}

#[tokio::test]
async fn probe_finds_the_mixer_at_that_ip_without_waiting_the_timeout() {
    let addr = spawn_responder(vec![
        OscType::String("127.0.0.1".into()),
        OscType::String("XR18-TEST".into()),
        OscType::String("XR18".into()),
        OscType::String("1.17".into()),
    ])
    .await;
    let discovery = OscDiscovery::with_target(addr);
    let start = std::time::Instant::now();

    let found = discovery
        .probe(addr.ip(), Duration::from_secs(5))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(found.name(), "XR18-TEST");
    assert!(start.elapsed() < Duration::from_secs(2));
    assert!(discovery.local_addr_for(addr.ip()).is_some());
}

#[tokio::test]
async fn probe_is_none_when_nobody_answers() {
    let silent = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let addr = silent.local_addr().unwrap();

    let found = OscDiscovery::with_target(addr)
        .probe(addr.ip(), Duration::from_millis(200))
        .await
        .unwrap();

    assert_eq!(found, None);
}

#[tokio::test]
async fn query_is_repeated_when_the_first_one_is_lost() {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let addr = socket.local_addr().unwrap();
    tokio::spawn(async move {
        let mut buf = [0_u8; 1024];
        // La primera consulta se "pierde"; se responde a la segunda.
        socket.recv_from(&mut buf).await.unwrap();
        let (_, from) = socket.recv_from(&mut buf).await.unwrap();
        let reply = OscPacket::Message(OscMessage {
            addr: "/ch/01/config/name".into(),
            args: vec![OscType::String("Bombo".into())],
        });
        let bytes = rosc::encoder::encode(&reply).unwrap();
        socket.send_to(&bytes, from).await.unwrap();
    });
    let mixer = OscMixer::connect(addr)
        .await
        .unwrap()
        .with_request_timeout(Duration::from_millis(100));

    let name = mixer.get_name(ChannelId::input(1).unwrap()).await.unwrap();

    assert_eq!(name.as_str(), "Bombo");
}

#[tokio::test]
async fn the_reply_to_a_query_is_not_reported_as_a_change() {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let addr = socket.local_addr().unwrap();
    tokio::spawn(async move {
        let mut buf = [0_u8; 1024];
        let (_, from) = socket.recv_from(&mut buf).await.unwrap();
        // La respuesta a la consulta y, detras, un cambio que nadie ha pedido.
        for (addr, value) in [("/ch/01/mix/fader", 0.75), ("/ch/02/mix/fader", 0.5)] {
            let message = OscPacket::Message(OscMessage {
                addr: addr.into(),
                args: vec![OscType::Float(value)],
            });
            let bytes = rosc::encoder::encode(&message).unwrap();
            socket.send_to(&bytes, from).await.unwrap();
        }
    });
    let mixer = OscMixer::connect(addr).await.unwrap();

    mixer.get_fader(ChannelId::input(1).unwrap()).await.unwrap();
    let event = tokio::time::timeout(Duration::from_secs(2), mixer.next_event())
        .await
        .unwrap()
        .unwrap();

    assert!(
        matches!(event, MixerEvent::FaderChanged { channel, .. } if channel == ChannelId::input(2).unwrap()),
        "{event:?}"
    );
}
