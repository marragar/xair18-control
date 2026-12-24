//! Un movil conectado. Traduce mensajes JSON a casos de uso, con los permisos
//! que tenga en cada momento. Sin logica propia: los limites estan en
//! `application`.
//!
//! Protocolo (WebSocket, texto JSON):
//! - movil: `{"token": "..."}`; la app: `{"hello": {...}}` o `{"denied": "..."}`.
//!   El `hello` se repite cuando cambian los permisos.
//! - movil: `{"seq": 1, "cmd": "...", "args": {...}}`; la app:
//!   `{"seq": 1, "ok": ...}` o `{"seq": 1, "error": "..."}`.
//!   La orden `notify` avisa al tecnico (spec 101).
//! - la app, sin pedirlo: `{"event": {...}}`, `{"reload": true}` y, si se quita
//!   el acceso, `{"denied": "..."}`.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::broadcast::error::RecvError;
use tokio::time::Instant;
use xair_application::MusicianMix;
use xair_domain::Fader;

use super::book::{Connection, Kind, Problem, View};
use super::{MixerSource, Shared};
use crate::dto::{
    finite_db, parse_strip, strip_id, ChannelStateDto, MixerEventDto, NudgeDto, SendDto,
};
use crate::hub::HubMessage;

/// Lo que tiene un movil para presentar su codigo.
const HELLO_TIMEOUT: Duration = Duration::from_secs(10);
/// Pings sin contestar tras los que se da a un movil por perdido.
const MISSED_BEATS: u32 = 3;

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

#[derive(Debug, Default, Deserialize)]
struct Args {
    id: Option<String>,
    bus: Option<u8>,
    value: Option<f32>,
    up: Option<bool>,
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

fn denied(reason: &str) -> Value {
    json!({ "denied": reason })
}

fn welcome(view: &View) -> Value {
    let ceiling = (view.grant.ceiling != Fader::MAX).then(|| view.grant.ceiling.to_db());
    json!({ "hello": {
        "bus": view.grant.bus.number(),
        "master": view.grant.master,
        "ceiling": ceiling,
        "paused": view.paused,
        "own": view.own.iter().map(|c| strip_id(*c)).collect::<Vec<_>>(),
        "token": view.token,
        "notice": view.notice,
        "locked": view.grant.locked,
    } })
}

pub(super) async fn serve<S: MixerSource>(
    mut socket: WebSocket,
    shared: Arc<Shared<S>>,
    kind: Kind,
) {
    let Some(token) = hello(&mut socket).await else {
        return;
    };
    let mut changes = shared.book.subscribe();
    let entry = match shared.book.connect(&token, kind) {
        Ok(Some(connection)) => connection.view().map(|view| (connection, view)),
        _ => None,
    };
    let Some((connection, mut view)) = entry else {
        let reason = "Esta invitación ya no vale. Pide el código al técnico.";
        send(&mut socket, &denied(reason)).await;
        return;
    };
    let origin = shared.next_origin();
    shared.hub.register(origin, view.grant.bus);
    let mut hub = shared.hub.subscribe();
    let mut stop = shared.stop.subscribe();
    if !send(&mut socket, &welcome(&view)).await {
        return;
    }
    // Un movil que se queda sin red no avisa: sin preguntarle seguiria figurando
    // como conectado y ocupando plaza. El navegador contesta solo a los pings.
    let mut beat = tokio::time::interval(shared.heartbeat);
    let mut heard = Instant::now();
    loop {
        let out = tokio::select! {
            _ = beat.tick() => {
                if heard.elapsed() > shared.heartbeat * MISSED_BEATS
                    || socket.send(Message::Ping(Default::default())).await.is_err()
                {
                    break;
                }
                None
            }
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Text(text))) => {
                    let reply = match serde_json::from_str::<Request>(&text) {
                        Ok(request) => match connection.view() {
                            Some(now) => {
                                Some(answer(&shared, &connection, &now, origin, request).await)
                            }
                            None => None,
                        },
                        Err(_) => break,
                    };
                    // Despues de atenderlo: mientras tanto no se lee nada.
                    heard = Instant::now();
                    reply
                }
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {
                    heard = Instant::now();
                    None
                }
                _ => break,
            },
            change = hub.recv() => match change {
                Ok(HubMessage::Change { origin: from, event }) => {
                    (from != origin && !view.paused && view.grant.sees(&event))
                        .then(|| json!({ "event": MixerEventDto::from_event(&event) }))
                }
                // Con avisos perdidos, lo mas sencillo es volver a leer.
                Ok(HubMessage::Reload) | Err(RecvError::Lagged(_)) => Some(json!({ "reload": true })),
                Err(RecvError::Closed) => break,
            },
            changed = changes.changed() => {
                if changed.is_err() {
                    break;
                }
                let Some(now) = connection.view() else {
                    send(&mut socket, &denied("El técnico ha quitado tu acceso.")).await;
                    break;
                };
                if now == view {
                    None
                } else {
                    view = now;
                    Some(welcome(&view))
                }
            }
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
    connection: &Connection,
    view: &View,
    origin: u64,
    request: Request,
) -> Value {
    let result = if view.paused {
        Err("el técnico ha pausado tu acceso".to_owned())
    } else if request.cmd == "notify" {
        // Avisar no depende de que haya mesa.
        notify(connection, &request)
    } else {
        run(shared, view, origin, &request).await
    };
    match result {
        Ok(ok) => json!({ "seq": request.seq, "ok": ok }),
        Err(error) => json!({ "seq": request.seq, "error": error }),
    }
}

/// `{"kind": null}` retira el aviso.
fn notify(connection: &Connection, request: &Request) -> Result<Value, String> {
    let kind = request.args.get("kind").cloned().unwrap_or_default();
    let problem: Option<Problem> =
        serde_json::from_value(kind).map_err(|_| "aviso desconocido".to_owned())?;
    connection.notify(problem);
    Ok(Value::Null)
}

fn to_value(value: impl serde::Serialize) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}

/// Las mismas ordenes que entiende la app de escritorio, pero solo las de una
/// escucha.
async fn run<S: MixerSource>(
    shared: &Shared<S>,
    view: &View,
    origin: u64,
    request: &Request,
) -> Result<Value, String> {
    let grant = view.grant;
    let Args { id, bus, value, up } =
        serde_json::from_value(request.args.clone()).unwrap_or_default();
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
        // Lo suyo lo dice el tecnico, no el movil.
        "more_of_me" => {
            let up = up.ok_or("falta el sentido")?;
            let nudge = mix.more_of_me(&grant, &view.own, up).await.map_err(msg)?;
            to_value(NudgeDto::from(&nudge))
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
