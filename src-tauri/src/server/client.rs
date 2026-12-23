//! Un movil conectado. Traduce mensajes JSON a casos de uso, con los permisos
//! de su invitacion. Sin logica propia: los limites estan en `application`.
//!
//! Protocolo (WebSocket, texto JSON):
//! - movil: `{"token": "..."}`; la app: `{"hello": {...}}` o `{"denied": "..."}`.
//! - movil: `{"seq": 1, "cmd": "...", "args": {...}}`; la app:
//!   `{"seq": 1, "ok": ...}` o `{"seq": 1, "error": "..."}`.
//! - la app, sin pedirlo: `{"event": {...}}` y `{"reload": true}`.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::broadcast::error::RecvError;
use xair_application::{Grant, MusicianMix};
use xair_domain::Fader;

use super::{MixerSource, Shared};
use crate::dto::{finite_db, parse_strip, strip_id, ChannelStateDto, MixerEventDto, SendDto};
use crate::hub::HubMessage;

/// Lo que tiene un movil para presentar su codigo.
const HELLO_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Deserialize)]
struct Hello {
    token: String,
}

#[derive(Debug, Deserialize)]
struct Request {
    seq: u64,
    cmd: String,
    #[serde(default)]
    args: Value,
}

#[derive(Debug, Deserialize)]
struct Args {
    id: Option<String>,
    bus: Option<u8>,
    value: Option<f32>,
}

async fn send(socket: &mut WebSocket, value: &Value) -> bool {
    socket
        .send(Message::Text(value.to_string().into()))
        .await
        .is_ok()
}

async fn hello(socket: &mut WebSocket) -> Option<String> {
    let message = tokio::time::timeout(HELLO_TIMEOUT, socket.recv())
        .await
        .ok()??
        .ok()?;
    let Message::Text(text) = message else {
        return None;
    };
    serde_json::from_str::<Hello>(&text).ok().map(|h| h.token)
}

pub(super) async fn serve<S: MixerSource>(mut socket: WebSocket, shared: Arc<Shared<S>>) {
    let Some(token) = hello(&mut socket).await else {
        return;
    };
    let Some(grant) = shared.book.grant_for(&token) else {
        let denied = json!({ "denied": "Esta invitación ya no vale. Pide el código al técnico." });
        send(&mut socket, &denied).await;
        return;
    };
    let origin = shared.next_origin();
    let mut hub = shared.hub.subscribe();
    let mut stop = shared.stop.subscribe();
    let welcome = json!({ "hello": { "bus": grant.bus.number(), "master": grant.master } });
    if !send(&mut socket, &welcome).await {
        return;
    }
    loop {
        let out = tokio::select! {
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Text(text))) => {
                    match serde_json::from_str::<Request>(&text) {
                        Ok(request) => Some(answer(&shared, grant, origin, request).await),
                        Err(_) => break,
                    }
                }
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => None,
                _ => break,
            },
            change = hub.recv() => match change {
                Ok(HubMessage::Change { origin: from, event }) => {
                    (from != origin && grant.sees(&event))
                        .then(|| json!({ "event": MixerEventDto::from_event(&event) }))
                }
                // Con avisos perdidos, lo mas sencillo es volver a leer.
                Ok(HubMessage::Reload) | Err(RecvError::Lagged(_)) => Some(json!({ "reload": true })),
                Err(RecvError::Closed) => break,
            },
            _ = stop.changed() => break,
        };
        if let Some(out) = out {
            if !send(&mut socket, &out).await {
                break;
            }
        }
    }
}

async fn answer<S: MixerSource>(
    shared: &Shared<S>,
    grant: Grant,
    origin: u64,
    request: Request,
) -> Value {
    match run(shared, grant, origin, &request).await {
        Ok(ok) => json!({ "seq": request.seq, "ok": ok }),
        Err(error) => json!({ "seq": request.seq, "error": error }),
    }
}

fn to_value(value: impl serde::Serialize) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}

/// Las mismas ordenes que entiende la app de escritorio, pero solo las de una
/// escucha.
async fn run<S: MixerSource>(
    shared: &Shared<S>,
    grant: Grant,
    origin: u64,
    request: &Request,
) -> Result<Value, String> {
    let Args { id, bus, value } = serde_json::from_value(request.args.clone()).unwrap_or(Args {
        id: None,
        bus: None,
        value: None,
    });
    if bus.is_some_and(|b| b != grant.bus.number()) {
        return Err("esa escucha no es la tuya".to_owned());
    }
    let mixer = shared
        .source
        .current()
        .await
        .ok_or_else(|| "la app no está conectada a la mesa".to_owned())?;
    let mix = MusicianMix::new(shared.hub.observe(mixer, origin));
    let msg = |e: xair_application::AppError| e.to_string();
    let channel = || parse_strip(id.as_deref().ok_or("falta la tira")?);
    let fader = || Fader::new(value.ok_or("falta el valor")?).map_err(|e| e.to_string());
    let own_bus = || {
        let own = grant.bus.channel().map_err(|e| e.to_string())?;
        if channel()? == own {
            Ok(())
        } else {
            Err("solo puedes tocar tu escucha".to_owned())
        }
    };

    match request.cmd.as_str() {
        "get_strips" => {
            let strips = mix.strips(&grant).await.map_err(msg)?;
            let linked = false;
            to_value(
                strips
                    .iter()
                    .map(|s| ChannelStateDto::label(strip_id(s.channel), s, linked))
                    .collect::<Vec<_>>(),
            )
        }
        "get_bus_sends" => {
            let sends = mix.sends(&grant).await.map_err(msg)?;
            to_value(sends.iter().map(SendDto::from).collect::<Vec<_>>())
        }
        "set_send_level" => {
            let set = mix
                .set_send(&grant, channel()?, fader()?)
                .await
                .map_err(msg)?;
            Ok(json!({ "level": set.value(), "db": finite_db(set) }))
        }
        "set_fader" => {
            own_bus()?;
            let fader = fader()?;
            mix.set_master(&grant, fader).await.map_err(msg)?;
            to_value(finite_db(fader))
        }
        "toggle_mute" => {
            own_bus()?;
            let mute = mix.toggle_master_mute(&grant).await.map_err(msg)?;
            to_value(mute.is_muted())
        }
        _ => Err("no permitido".to_owned()),
    }
}
