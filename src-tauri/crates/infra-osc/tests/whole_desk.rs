//! Guardar y recuperar la mesa entera contra una mesa falsa en loopback que se
//! porta como la de verdad: redondea y descarta los mensajes en rafaga.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rosc::{OscMessage, OscPacket, OscType};
use tokio::net::UdpSocket;
use xair_application::{
    Applied, ApplyDesk, CompareDesk, DeleteSnapshot, MixerPort, ReadDesk, RenameSnapshot,
    SaveSnapshot,
};
use xair_domain::{
    BusId, ChannelId, ChannelName, ControlValue, EqBand, Fader, FxId, FxParam, InsertSlot, Mute,
    Output, OutputKind, Param, ParamValue, Route, Setting, SnapshotId, SnapshotName,
};
use xair_infra_osc::OscMixer;

/// Lo que llega antes de este tiempo tras una escritura se pierde.
const DEAF: Duration = Duration::from_millis(5);
/// Lo que tarda en verse el nombre de una escena.
const SLOW_NAME: Duration = Duration::from_millis(900);

/// Pasos del recorrido, segun `docs/knowledge/protocol/channel-processing.md`.
fn steps(addr: &str) -> f32 {
    match addr.rsplit('/').next().unwrap_or_default() {
        "q" => 72.0,
        "f" => 201.0,
        "hpf" | "hold" | "release" => 101.0,
        "fader" => 1024.0,
        "g" => 121.0,
        "weight" => 49.0,
        _ => 161.0,
    }
}

fn initial(addr: &str) -> OscType {
    let last = addr.rsplit('/').next().unwrap_or_default();
    // Enlaces y salida principal: enteros.
    let whole = ["/config/chlink/", "/config/buslink/", "/routing/main/"];
    if whole.iter().any(|prefix| addr.starts_with(prefix)) {
        return OscType::Int(0);
    }
    match last {
        "name" => OscType::String(String::new()),
        // La entrada 1 usa la fuente 0, y asi todas.
        "insrc" => OscType::Int(addr[4..6].parse::<i32>().unwrap() - 1),
        "on" | "hpon" | "invert" | "phantom" | "color" | "tap" | "mode" | "keysrc" | "type"
        | "det" | "env" | "ratio" | "auto" | "rtnsw" | "group" | "X" | "sel" | "src" => {
            OscType::Int(0)
        }
        _ => OscType::Float(0.5),
    }
}

async fn spawn_desk() -> SocketAddr {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let addr = socket.local_addr().unwrap();
    tokio::spawn(async move {
        let mut values: HashMap<String, OscType> = HashMap::new();
        let mut names: HashMap<String, Instant> = HashMap::new();
        let mut last_write: Option<Instant> = None;
        let mut buf = [0_u8; 1024];
        loop {
            let (len, from) = socket.recv_from(&mut buf).await.unwrap();
            if last_write.is_some_and(|t| t.elapsed() < DEAF) {
                continue;
            }
            let (_, packet) = rosc::decoder::decode_udp(&buf[..len]).unwrap();
            let OscPacket::Message(msg) = packet else {
                panic!("expected a message");
            };
            if let Some(value) = msg.args.first().cloned() {
                last_write = Some(Instant::now());
                let value = match value {
                    OscType::Float(v) => {
                        let last = steps(&msg.addr) - 1.0;
                        // La mesa se queda en el paso de abajo; el margen es por
                        // el error de `f32` en un paso exacto.
                        OscType::Float((v * last + 1e-3).floor() / last)
                    }
                    other => other,
                };
                let (key, value) = match (msg.addr.as_str(), value) {
                    ("/-snap/save", OscType::Int(n)) => {
                        (format!("/-snap/{n:02}/name"), values["/-snap/name"].clone())
                    }
                    ("/-snap/delete", OscType::Int(n)) => (
                        format!("/-snap/{n:02}/name"),
                        OscType::String(String::new()),
                    ),
                    (addr, value) => (addr.to_owned(), value),
                };
                if key.starts_with("/-snap/") {
                    names.insert(key.clone(), Instant::now());
                }
                values.insert(key, value);
                continue;
            }
            let fresh = names
                .get(&msg.addr)
                .is_some_and(|t| t.elapsed() < SLOW_NAME);
            let value = if fresh {
                OscType::String("lo de antes".to_owned())
            } else {
                let known = values.get(&msg.addr).cloned();
                known.unwrap_or_else(|| initial(&msg.addr))
            };
            let reply = OscPacket::Message(OscMessage {
                addr: msg.addr,
                args: vec![value],
            });
            let bytes = rosc::encoder::encode(&reply).unwrap();
            socket.send_to(&bytes, from).await.unwrap();
        }
    });
    addr
}

fn ch(n: u8) -> ChannelId {
    ChannelId::input(n).unwrap()
}

async fn move_things(mixer: &OscMixer, position: f32) {
    let bus = BusId::new(3).unwrap();
    for n in 1..=4 {
        mixer
            .set_fader(ch(n), Fader::new(position).unwrap())
            .await
            .unwrap();
        mixer
            .set_send_level(ch(n), bus, Fader::new(position).unwrap())
            .await
            .unwrap();
        for band in EqBand::ALL {
            for param in [
                Param::EqQ(band),
                Param::EqFrequency(band),
                Param::EqGain(band),
            ] {
                let setting = Setting::at(param, position).unwrap();
                mixer.set_param(ch(n), setting).await.unwrap();
            }
        }
    }
}

#[tokio::test]
async fn the_whole_desk_is_read_and_comes_back() {
    let mixer = Arc::new(OscMixer::connect(spawn_desk().await).await.unwrap());
    move_things(&mixer, 0.507).await;
    let read = ReadDesk::new(Arc::clone(&mixer));
    let saved = read.execute().await.unwrap();
    assert_eq!(saved.missing, 0);

    move_things(&mixer, 0.2).await;
    // Spec 164: efectos, envios, inserts, enlaces y salidas.
    let fx = FxId::new(2).unwrap();
    let level = ParamValue::Level(0.9);
    mixer
        .set_effect_param(fx, FxParam::new(1).unwrap(), level)
        .await
        .unwrap();
    mixer
        .set_fx_send_level(ch(1), fx, Fader::UNITY)
        .await
        .unwrap();
    mixer
        .set_insert_slot(ch(2), InsertSlot::new(3).unwrap())
        .await
        .unwrap();
    mixer.set_stereo_link(ch(5), true).await.unwrap();
    let aux = Output::new(OutputKind::Aux, 1).unwrap();
    mixer.set_route(Route::new(aux, 7).unwrap()).await.unwrap();
    mixer.set_mute(ch(9), Mute::MUTED).await.unwrap();
    let name = ChannelName::new("Voz").unwrap();
    mixer.set_name(ch(9), name).await.unwrap();

    // Lo que se ha movido a mano no se comprueba: con la maquina cargada, la mesa
    // falsa puede haber perdido algo. Se cuenta lo que hay de verdad.
    let now = read.execute().await.unwrap();
    let changed = saved.desk.changes_from(&now.desk).0.len();
    assert!(changed > 40, "{changed}");
    let apply = ApplyDesk::new(Arc::clone(&mixer));
    let applied = apply.execute(&saved.desk).await;
    assert_eq!(applied, Ok(Applied { changed, failed: 0 }));
    let again = read.execute().await.unwrap();
    assert_eq!(saved.desk.changes_from(&again.desk), (Vec::new(), 0));
}

#[tokio::test]
async fn a_value_between_two_steps_is_not_a_failure() {
    let mixer = Arc::new(OscMixer::connect(spawn_desk().await).await.unwrap());
    let compare = CompareDesk::new(Arc::clone(&mixer));
    compare.remember().await.unwrap();
    assert_eq!(compare.differences().await, Ok(Vec::new()));

    // Una copia hecha en otra mesa puede traer un Q que aqui cae entre dos pasos.
    let mut desk = xair_domain::Desk::default();
    let q = Setting::at(Param::EqQ(EqBand::ALL[0]), 0.4929).unwrap();
    desk.push(ch(1), ControlValue::Param(q));
    mixer
        .set_param(ch(1), Setting::at(q.param(), 0.1).unwrap())
        .await
        .unwrap();
    let applied = ApplyDesk::new(mixer).execute(&desk).await;
    assert_eq!(
        applied,
        Ok(Applied {
            changed: 1,
            failed: 0
        })
    );
}

#[tokio::test]
async fn a_scene_name_is_asked_once_the_desk_has_stored_it() {
    let mixer = Arc::new(OscMixer::connect(spawn_desk().await).await.unwrap());
    let id = SnapshotId::new(7).unwrap();
    let name = |text| SnapshotName::new(text).unwrap();
    let saved = SaveSnapshot::new(Arc::clone(&mixer));
    assert_eq!(saved.execute(id, name("Grupo")).await, Ok(name("Grupo")));
    let renamed = RenameSnapshot::new(Arc::clone(&mixer));
    assert_eq!(renamed.execute(id, name("Bis")).await, Ok(name("Bis")));
    let deleted = DeleteSnapshot::new(mixer).execute(id).await;
    assert_eq!(deleted, Ok(name("")));
}
