#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};
use xair_domain::{BusId, ChannelId, Fader};
use xair_infra_fake::FakeMixer;

use super::{asset_path, Assets, Book, MixerSource, Problem, Server};
use crate::hub::{Hub, DESKTOP};

struct Source(Arc<FakeMixer>);

impl MixerSource for Source {
    type Mixer = FakeMixer;
    async fn current(&self) -> Option<Arc<FakeMixer>> {
        Some(Arc::clone(&self.0))
    }
}

struct Files;

impl Assets for Files {
    fn get(&self, path: &str) -> Option<(Vec<u8>, String)> {
        (path == "index.html").then(|| (b"<html>hola</html>".to_vec(), "text/html".to_owned()))
    }
}

struct Rig {
    mixer: Arc<FakeMixer>,
    hub: Hub,
    book: Arc<Book>,
    tokens: Vec<(BusId, String)>,
    server: Server,
}

async fn rig() -> Rig {
    rig_beating(Duration::from_secs(10)).await
}

async fn rig_beating(heartbeat: Duration) -> Rig {
    let mixer = Arc::new(FakeMixer::new());
    let hub = Hub::new();
    let book = Arc::new(Book::default());
    let tokens = book.invites().unwrap();
    let server = Server::launch(
        // Lejos del 8080 para no chocar con nada.
        47_800,
        Arc::new(Source(Arc::clone(&mixer))),
        Box::new(Files),
        hub.clone(),
        Arc::clone(&book),
        heartbeat,
    )
    .await
    .unwrap();
    Rig {
        mixer,
        hub,
        book,
        tokens,
        server,
    }
}

type Phone = WebSocketStream<MaybeTlsStream<TcpStream>>;

async fn say(phone: &mut Phone, value: Value) {
    phone.send(Message::text(value.to_string())).await.unwrap();
}

/// Lo siguiente que dice la app, sin contar los pings.
async fn next_text(phone: &mut Phone) -> Option<String> {
    while let Some(Ok(message)) = phone.next().await {
        if let Message::Text(text) = message {
            return Some(text.to_string());
        }
    }
    None
}

async fn hear(phone: &mut Phone) -> Value {
    let text = tokio::time::timeout(Duration::from_secs(5), next_text(phone))
        .await
        .expect("sin respuesta")
        .expect("conexion cerrada");
    serde_json::from_str(&text).unwrap()
}

async fn join(rig: &Rig, token: &str) -> (Phone, Value) {
    let url = format!("ws://127.0.0.1:{}/ws", rig.server.port());
    let (mut phone, _) = connect_async(url).await.unwrap();
    say(&mut phone, json!({ "token": token })).await;
    let reply = hear(&mut phone).await;
    (phone, reply)
}

async fn ask(phone: &mut Phone, cmd: &str, args: Value) -> Value {
    say(phone, json!({ "seq": 7, "cmd": cmd, "args": args })).await;
    hear(phone).await
}

#[tokio::test]
async fn a_wrong_code_does_not_get_in() {
    let rig = rig().await;
    let (_, reply) = join(&rig, "no-vale").await;
    assert!(reply["denied"].is_string());
}

#[tokio::test]
async fn a_phone_only_touches_its_bus() {
    let rig = rig().await;
    let (mut phone, hello) = join(&rig, &rig.tokens[1].1).await;
    assert_eq!(hello["hello"]["bus"], 2);

    let strips = ask(&mut phone, "get_strips", json!({})).await;
    assert_eq!(strips["ok"].as_array().unwrap().len(), 22);
    let sends = ask(&mut phone, "get_bus_sends", json!({ "bus": 2 })).await;
    assert_eq!(sends["ok"].as_array().unwrap().len(), 21);

    let set = ask(
        &mut phone,
        "set_send_level",
        json!({ "id": "ch1", "bus": 2, "value": 0.5 }),
    )
    .await;
    assert_eq!(set["ok"]["level"], 0.5);
    let ch1 = ChannelId::input(1).unwrap();
    let bus2 = BusId::new(2).unwrap();
    assert_eq!(rig.mixer.send_level(ch1, bus2).value(), 0.5);

    for (cmd, args) in [
        (
            "set_send_level",
            json!({ "id": "ch1", "bus": 1, "value": 1.0 }),
        ),
        ("get_bus_sends", json!({ "bus": 1 })),
        ("set_fader", json!({ "id": "lr", "value": 1.0 })),
        ("set_fader", json!({ "id": "ch1", "value": 1.0 })),
        ("toggle_mute", json!({ "id": "bus1" })),
        ("set_gain", json!({ "id": "ch1", "db": 60.0 })),
        ("set_phantom", json!({ "id": "ch1", "on": true })),
    ] {
        let reply = ask(&mut phone, cmd, args.clone()).await;
        assert!(reply["error"].is_string(), "{cmd} {args}: {reply}");
    }
    assert_eq!(rig.mixer.fader(ChannelId::main()), Fader::MIN);
    assert_eq!(rig.mixer.fader(ch1), Fader::MIN);
}

#[tokio::test]
async fn changes_reach_the_others_but_not_their_author() {
    let rig = rig().await;
    let token = rig.tokens[0].1.clone();
    let (mut one, _) = join(&rig, &token).await;
    let (mut two, _) = join(&rig, &token).await;
    let mut desktop = rig.hub.subscribe();

    let set = ask(
        &mut one,
        "set_send_level",
        json!({ "id": "ch3", "bus": 1, "value": 0.75 }),
    )
    .await;
    // Lo siguiente que oye el autor es su respuesta, no su propio aviso.
    assert_eq!(set["seq"], 7);
    let heard = hear(&mut two).await;
    assert_eq!(heard["event"]["kind"], "send");
    assert_eq!(heard["event"]["id"], "ch3");
    assert!(desktop.try_recv().is_ok());

    // Lo que hace el tecnico llega al movil; lo que no le incumbe, no.
    let mixer = rig.hub.observe(Arc::clone(&rig.mixer), DESKTOP);
    let lr = ChannelId::main();
    let bus = ChannelId::bus(1).unwrap();
    xair_application::MixerPort::set_fader(&*mixer, lr, Fader::UNITY)
        .await
        .unwrap();
    xair_application::MixerPort::set_fader(&*mixer, bus, Fader::UNITY)
        .await
        .unwrap();
    assert_eq!(hear(&mut two).await["event"]["id"], "bus1");
}

#[tokio::test]
async fn more_of_me_uses_the_channels_the_technician_marked() {
    let rig = rig().await;
    let (mut phone, _) = join(&rig, &rig.tokens[0].1).await;
    let up = json!({ "bus": 1, "up": true, "ids": ["ch5"] });

    // Lo que diga el movil no cuenta: sin canales marcados no hay nada que subir.
    let none = ask(&mut phone, "more_of_me", up.clone()).await;
    assert!(none["error"].is_string(), "{none}");

    rig.book
        .set_own(BusId::new(1).unwrap(), vec![ChannelId::input(2).unwrap()]);
    hear(&mut phone).await;
    let done = ask(&mut phone, "more_of_me", up).await;
    assert_eq!(done["ok"]["sends"][0]["id"], "ch2");
    assert_eq!(done["ok"]["atCeiling"], false);
    let bus1 = BusId::new(1).unwrap();
    assert!(rig.mixer.send_level(ChannelId::input(2).unwrap(), bus1) > Fader::MIN);
    assert_eq!(
        rig.mixer.send_level(ChannelId::input(5).unwrap(), bus1),
        Fader::MIN
    );
}

#[tokio::test]
async fn a_notice_reaches_the_technician_and_back() {
    let rig = rig().await;
    let (mut phone, hello) = join(&rig, &rig.tokens[3].1).await;
    assert_eq!(hello["hello"]["notice"], Value::Null);

    let sent = ask(&mut phone, "notify", json!({ "kind": "cant_hear" })).await;
    assert!(sent.get("error").is_none(), "{sent}");
    assert_eq!(hear(&mut phone).await["hello"]["notice"], "cant_hear");
    assert_eq!(rig.book.notices()[0].problem, Problem::CantHear);
    let unknown = ask(&mut phone, "notify", json!({ "kind": "otra cosa" })).await;
    assert!(unknown["error"].is_string());

    // Cuando el tecnico lo ve, el movil se entera.
    rig.book.seen(rig.book.notices()[0].id);
    assert_eq!(hear(&mut phone).await["hello"]["notice"], Value::Null);
}

#[tokio::test]
async fn a_phone_that_stops_answering_is_let_go() {
    let rig = rig_beating(Duration::from_millis(100)).await;
    let (mut alive, _) = join(&rig, &rig.tokens[0].1).await;
    // El otro no vuelve a leer, asi que tampoco contesta a los pings.
    let (_silent, _) = join(&rig, &rig.tokens[1].1).await;

    // Leer es lo que hace que `alive` conteste.
    let _ = tokio::time::timeout(Duration::from_secs(1), next_text(&mut alive)).await;

    let connected: Vec<bool> = rig.book.devices().iter().map(|d| d.connected).collect();
    assert_eq!(connected, [true, false]);
}

#[tokio::test]
async fn stopping_the_server_drops_the_phones() {
    let rig = rig().await;
    let (mut phone, _) = join(&rig, &rig.tokens[0].1).await;
    drop(rig.server);
    let next = tokio::time::timeout(Duration::from_secs(5), next_text(&mut phone))
        .await
        .expect("sigue conectado");
    assert_eq!(next, None);
}

#[tokio::test]
async fn the_technician_limits_pauses_and_removes() {
    let rig = rig().await;
    let (mut phone, hello) = join(&rig, &rig.tokens[0].1).await;
    assert_eq!(hello["hello"]["ceiling"], 0.0);
    let id = rig.book.devices()[0].id;
    assert!(rig.book.devices()[0].connected);
    let level = |v: f32| json!({ "id": "ch1", "bus": 1, "value": v });

    // De entrada no se pasa de 0 dB.
    let set = ask(&mut phone, "set_send_level", level(1.0)).await;
    assert_eq!(set["ok"]["level"], 0.75);

    rig.book.set_rules(id, false, Fader::MAX).unwrap();
    let changed = hear(&mut phone).await;
    assert_eq!(changed["hello"]["master"], false);
    assert_eq!(changed["hello"]["ceiling"], Value::Null);
    let denied = ask(
        &mut phone,
        "set_fader",
        json!({ "id": "bus1", "value": 0.5 }),
    )
    .await;
    assert!(denied["error"].is_string());
    assert_eq!(
        ask(&mut phone, "set_send_level", level(1.0)).await["ok"]["level"],
        1.0
    );

    rig.book
        .set_own(BusId::new(1).unwrap(), vec![ChannelId::input(2).unwrap()]);
    assert_eq!(hear(&mut phone).await["hello"]["own"], json!(["ch2"]));

    rig.book.set_paused(id, true).unwrap();
    assert_eq!(hear(&mut phone).await["hello"]["paused"], true);
    let paused = ask(&mut phone, "get_bus_sends", json!({ "bus": 1 })).await;
    assert!(paused["error"].is_string());

    rig.book.remove(id).unwrap();
    assert!(hear(&mut phone).await["denied"].is_string());
    let token = hello["hello"]["token"].as_str().unwrap();
    assert!(join(&rig, token).await.1["denied"].is_string());
}

async fn http(port: u16, path: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let request = format!("GET {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut out = String::new();
    stream.read_to_string(&mut out).await.unwrap();
    out
}

#[tokio::test]
async fn serves_the_app_and_nothing_outside_it() {
    let rig = rig().await;
    let port = rig.server.port();
    assert!(http(port, "/").await.contains("hola"));
    for path in ["/../Cargo.toml", "/assets/..%2f..%2fx", "/no-existe"] {
        assert!(http(port, path).await.starts_with("HTTP/1.1 404"), "{path}");
    }
}

#[test]
fn asset_paths_are_plain_names() {
    assert_eq!(asset_path("/"), Some("index.html"));
    assert_eq!(asset_path("/assets/a-B_1.js"), Some("assets/a-B_1.js"));
    for bad in [
        "/..",
        "/a/../b",
        "//etc/passwd",
        "/.env",
        "/a%2e",
        "/a\\b",
        "x",
    ] {
        assert_eq!(asset_path(bad), None, "{bad}");
    }
}
