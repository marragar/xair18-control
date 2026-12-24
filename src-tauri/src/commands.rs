//! Comandos Tauri. FINOS: convertir DTO <-> dominio y llamar a un caso de
//! uso. Nada de logica de negocio ni de OSC aqui (CLAUDE.md, regla 5).
//!
//! Los argumentos llegan desde JS en camelCase (`timeoutMs` -> `timeout_ms`).

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use qrcode::render::svg;
use qrcode::QrCode;
use tauri::{AppHandle, State};
use xair_application::Grant;
use xair_domain::{BusId, Fader, FxId};
use xair_infra_osc::XAIR_PORT;

use crate::dto::{
    finite_db, parse_bus, parse_source, parse_strip, strip_id, ChannelStateDto, DeviceDto,
    EffectDto, FxParamDto, FxSendDto, InsertDto, InviteDto, LinkDto, MixerInfoDto, NoticeDto,
    NudgeDto, ParamValueDto, SendDto, ServerDto,
};
use crate::server::{local_addresses, Assets, DeviceInfo, Kind, Server, PORT};
use crate::state::{AppAssets, AppState, Session};

type CmdResult<T> = Result<T, String>;

fn msg(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Spec 001, RF-9.
#[tauri::command]
pub async fn discover_mixers(
    state: State<'_, AppState>,
    timeout_ms: u32,
) -> CmdResult<Vec<MixerInfoDto>> {
    let mixers = state
        .discover
        .execute(Duration::from_millis(timeout_ms.into()))
        .await
        .map_err(msg)?;
    Ok(mixers.iter().map(MixerInfoDto::from).collect())
}

/// Spec 052, RF-4. `null` = nadie respondio en esa IP.
#[tauri::command]
pub async fn find_mixer(
    state: State<'_, AppState>,
    ip: String,
    timeout_ms: u32,
) -> CmdResult<Option<MixerInfoDto>> {
    let ip: Ipv4Addr = ip.parse().map_err(|_| format!("IP no valida: {ip}"))?;
    let found = state
        .find
        .execute(IpAddr::V4(ip), Duration::from_millis(timeout_ms.into()))
        .await
        .map_err(msg)?;
    Ok(found.as_ref().map(MixerInfoDto::from))
}

/// Spec 002, RF-1.
#[tauri::command]
pub async fn connect_mixer(
    app: AppHandle,
    state: State<'_, AppState>,
    ip: String,
) -> CmdResult<()> {
    let ip: IpAddr = ip.parse().map_err(|_| format!("IP no valida: {ip}"))?;
    state.replace_session(None).await;
    let local = state.local_addr_for(ip);
    let session = Session::connect(
        app,
        SocketAddr::new(ip, XAIR_PORT),
        local,
        &state.hub,
        &state.links,
    )
    .await
    .map_err(msg)?;
    state.replace_session(Some(session)).await;
    Ok(())
}

/// Spec 002, RF-2.
#[tauri::command]
pub async fn disconnect_mixer(state: State<'_, AppState>) -> CmdResult<()> {
    state.replace_session(None).await;
    Ok(())
}

/// Spec 002, RF-3. Estado de todas las tiras.
#[tauri::command]
pub async fn get_strips(state: State<'_, AppState>) -> CmdResult<Vec<ChannelStateDto>> {
    let session = state.session().await?;
    let strips = session.get_strips.execute().await.map_err(msg)?;
    Ok(strips
        .iter()
        .map(|(channel, snapshot)| ChannelStateDto::new(strip_id(*channel), snapshot))
        .collect())
}

/// Spec 002, RF-4. Devuelve los dB resultantes (`null` = -inf) para que la UI
/// muestre el valor sin reimplementar la curva.
#[tauri::command]
pub async fn set_fader(
    state: State<'_, AppState>,
    id: String,
    value: f32,
) -> CmdResult<Option<f32>> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let fader = Fader::new(value).map_err(msg)?;
    // Por aqui, para que las escuchas que siguen a la principal se enteren.
    session
        .technician
        .lock()
        .await
        .set_fader(channel, fader)
        .await
        .map_err(msg)?;
    Ok(finite_db(fader))
}

/// Spec 002, RF-5. Devuelve el nuevo estado `muted`.
#[tauri::command]
pub async fn toggle_mute(state: State<'_, AppState>, id: String) -> CmdResult<bool> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let mute = session.toggle_mute.execute(channel).await.map_err(msg)?;
    Ok(mute.is_muted())
}

/// Spec 012.
#[tauri::command]
pub async fn set_name(state: State<'_, AppState>, id: String, name: String) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    session.set_name.execute(channel, &name).await.map_err(msg)
}

/// Spec 012.
#[tauri::command]
pub async fn set_color(state: State<'_, AppState>, id: String, color: u8) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    session.set_color.execute(channel, color).await.map_err(msg)
}

/// Spec 013.
#[tauri::command]
pub async fn set_pan(state: State<'_, AppState>, id: String, value: f32) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    session.set_pan.execute(channel, value).await.map_err(msg)
}

/// Spec 014.
#[tauri::command]
pub async fn set_solo(state: State<'_, AppState>, id: String, on: bool) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    session.set_solo.execute(channel, on).await.map_err(msg)
}

/// Spec 014.
#[tauri::command]
pub async fn clear_solos(state: State<'_, AppState>) -> CmdResult<()> {
    let session = state.session().await?;
    session.clear_solos.execute().await.map_err(msg)
}

/// Spec 015. Devuelve la ganancia enviada, redondeada al paso de la mesa.
#[tauri::command]
pub async fn set_gain(state: State<'_, AppState>, id: String, db: f32) -> CmdResult<f32> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let gain = session.set_gain.execute(channel, db).await.map_err(msg)?;
    Ok(gain.db())
}

/// Spec 015.
#[tauri::command]
pub async fn set_phantom(state: State<'_, AppState>, id: String, on: bool) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    session.set_phantom.execute(channel, on).await.map_err(msg)
}

/// Spec 027. Lo que manda una tira a cada bus.
#[tauri::command]
pub async fn get_channel_sends(state: State<'_, AppState>, id: String) -> CmdResult<Vec<SendDto>> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let sends = session.get_sends.of_channel(channel).await.map_err(msg)?;
    Ok(sends.iter().map(SendDto::from).collect())
}

/// Spec 027. Lo que manda cada tira a un bus.
#[tauri::command]
pub async fn get_bus_sends(state: State<'_, AppState>, bus: u8) -> CmdResult<Vec<SendDto>> {
    let session = state.session().await?;
    let bus = BusId::new(bus).map_err(msg)?;
    let sends = session.get_sends.to_bus(bus).await.map_err(msg)?;
    Ok(sends.iter().map(SendDto::from).collect())
}

/// Spec 027. Devuelve los dB resultantes (`null` = -inf).
#[tauri::command]
pub async fn set_send_level(
    state: State<'_, AppState>,
    id: String,
    bus: u8,
    value: f32,
) -> CmdResult<Option<f32>> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let bus = BusId::new(bus).map_err(msg)?;
    let level = Fader::new(value).map_err(msg)?;
    session
        .technician
        .lock()
        .await
        .set_send(channel, bus, level)
        .await
        .map_err(msg)?;
    Ok(finite_db(level))
}

/// Spec 100. "Mas de mi" en un dispositivo bloqueado en `bus`, sin tope.
#[tauri::command]
pub async fn more_of_me(
    state: State<'_, AppState>,
    bus: u8,
    ids: Vec<String>,
    up: bool,
) -> CmdResult<NudgeDto> {
    let session = state.session().await?;
    let bus = parse_bus(bus)?;
    let grant = Grant {
        locked: state.links.locked().contains(&bus),
        ..Grant::full(bus)
    };
    let own = ids
        .iter()
        .map(|id| parse_strip(id))
        .collect::<CmdResult<Vec<_>>>()?;
    let nudge = session
        .mix
        .more_of_me(&grant, &own, up)
        .await
        .map_err(msg)?;
    Ok(NudgeDto::from(&nudge))
}

/// Spec 027.
#[tauri::command]
pub async fn set_send_tap(
    state: State<'_, AppState>,
    id: String,
    bus: u8,
    tap: u8,
) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let bus = BusId::new(bus).map_err(msg)?;
    session
        .set_send_tap
        .execute(channel, bus, tap)
        .await
        .map_err(msg)
}

/// Spec 028. Lo que manda una tira a cada efecto.
#[tauri::command]
pub async fn get_channel_fx_sends(
    state: State<'_, AppState>,
    id: String,
) -> CmdResult<Vec<FxSendDto>> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let sends = session.fx_sends.of_channel(channel).await.map_err(msg)?;
    Ok(sends.iter().map(FxSendDto::from).collect())
}

/// Spec 028. Quien manda a un efecto.
#[tauri::command]
pub async fn get_fx_sends(state: State<'_, AppState>, fx: u8) -> CmdResult<Vec<FxSendDto>> {
    let session = state.session().await?;
    let fx = FxId::new(fx).map_err(msg)?;
    let sends = session.fx_sends.to_fx(fx).await.map_err(msg)?;
    Ok(sends.iter().map(FxSendDto::from).collect())
}

/// Spec 028. Devuelve los dB resultantes (`null` = -inf).
#[tauri::command]
pub async fn set_fx_send_level(
    state: State<'_, AppState>,
    id: String,
    fx: u8,
    value: f32,
) -> CmdResult<Option<f32>> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let fx = FxId::new(fx).map_err(msg)?;
    let level = Fader::new(value).map_err(msg)?;
    session
        .fx_sends
        .set_level(channel, fx, level)
        .await
        .map_err(msg)?;
    Ok(finite_db(level))
}

/// Spec 028.
#[tauri::command]
pub async fn set_fx_send_tap(
    state: State<'_, AppState>,
    id: String,
    fx: u8,
    tap: u8,
) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let fx = FxId::new(fx).map_err(msg)?;
    session
        .fx_sends
        .set_tap(channel, fx, tap)
        .await
        .map_err(msg)
}

/// Spec 036. El algoritmo de cada procesador.
#[tauri::command]
pub async fn get_effects(state: State<'_, AppState>) -> CmdResult<Vec<EffectDto>> {
    let session = state.session().await?;
    let effects = session.fx_rack.effects().await.map_err(msg)?;
    Ok(effects
        .into_iter()
        .map(|(fx, effect)| EffectDto {
            fx: fx.number(),
            effect: effect.index(),
        })
        .collect())
}

/// Spec 036.
#[tauri::command]
pub async fn set_effect(state: State<'_, AppState>, fx: u8, effect: u8) -> CmdResult<()> {
    let session = state.session().await?;
    let fx = FxId::new(fx).map_err(msg)?;
    session.fx_rack.load(fx, effect).await.map_err(msg)
}

/// Spec 037. Los parametros del algoritmo cargado.
#[tauri::command]
pub async fn get_effect_params(state: State<'_, AppState>, fx: u8) -> CmdResult<Vec<FxParamDto>> {
    let session = state.session().await?;
    let fx = FxId::new(fx).map_err(msg)?;
    let params = session.fx_rack.params(fx).await.map_err(msg)?;
    Ok(params
        .into_iter()
        .map(|(param, value)| FxParamDto {
            param: param.number(),
            value: value.into(),
        })
        .collect())
}

/// Spec 037.
#[tauri::command]
pub async fn set_effect_param(
    state: State<'_, AppState>,
    fx: u8,
    param: u8,
    value: ParamValueDto,
) -> CmdResult<()> {
    let session = state.session().await?;
    let fx = FxId::new(fx).map_err(msg)?;
    session
        .fx_rack
        .set_param(fx, param, value.into())
        .await
        .map_err(msg)
}

/// Spec 029. El insert de cada tira que tiene.
#[tauri::command]
pub async fn get_inserts(state: State<'_, AppState>) -> CmdResult<Vec<InsertDto>> {
    let session = state.session().await?;
    let inserts = session.inserts.all().await.map_err(msg)?;
    Ok(inserts
        .into_iter()
        .map(|insert| InsertDto {
            id: strip_id(insert.channel),
            slot: insert.slot.index(),
            on: insert.on,
        })
        .collect())
}

/// Spec 029.
#[tauri::command]
pub async fn set_insert_slot(state: State<'_, AppState>, id: String, slot: u8) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    session.inserts.assign(channel, slot).await.map_err(msg)
}

/// Spec 029.
#[tauri::command]
pub async fn set_insert_on(state: State<'_, AppState>, id: String, on: bool) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    session.inserts.set_on(channel, on).await.map_err(msg)
}

/// Spec 058.
#[tauri::command]
pub async fn set_stereo_link(
    state: State<'_, AppState>,
    id: String,
    linked: bool,
) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    session
        .stereo_link
        .execute(channel, linked)
        .await
        .map_err(msg)
}

async fn server_dto(state: &AppState, port: u16) -> CmdResult<ServerDto> {
    let mixer = state.slot.get().await.map(|s| s.ip);
    let route = mixer.and_then(|ip| state.local_addr_for(ip));
    let invites = state.book.invites().map_err(msg)?;
    Ok(ServerDto {
        port,
        addresses: local_addresses(route, mixer),
        invites: invites
            .into_iter()
            .map(|(bus, token)| InviteDto {
                bus: bus.number(),
                token,
            })
            .collect(),
        devices: state.book.devices().into_iter().map(device_dto).collect(),
        notices: state.book.notices().iter().map(NoticeDto::from).collect(),
    })
}

fn device_dto(device: DeviceInfo) -> DeviceDto {
    DeviceDto {
        id: device.id,
        bus: device.grant.bus.number(),
        kind: match device.kind {
            Kind::Phone => "phone",
            Kind::Tablet => "tablet",
            Kind::Computer => "computer",
        },
        connected: device.connected,
        paused: device.paused,
        master: device.grant.master,
        ceiling: (device.grant.ceiling != Fader::MAX).then(|| device.grant.ceiling.to_db()),
    }
}

/// Spec 077. El codigo QR de `text` como imagen SVG.
#[tauri::command]
pub fn server_qr(text: String) -> CmdResult<String> {
    let code = QrCode::new(text.as_bytes()).map_err(msg)?;
    Ok(code
        .render::<svg::Color<'_>>()
        .min_dimensions(232, 232)
        .build())
}

/// Spec 077. Lo que puede hacer un movil. `ceiling` en dB; `null` = sin tope.
#[tauri::command]
pub fn musician_rules(
    state: State<'_, AppState>,
    id: u32,
    master: bool,
    ceiling: Option<f32>,
) -> CmdResult<()> {
    let ceiling = match ceiling {
        Some(db) => Fader::from_db(db).map_err(msg)?,
        None => Fader::MAX,
    };
    state.book.set_rules(id, master, ceiling);
    Ok(())
}

#[tauri::command]
pub fn musician_pause(state: State<'_, AppState>, id: u32, paused: bool) -> CmdResult<()> {
    state.book.set_paused(id, paused).map_err(msg)
}

#[tauri::command]
pub fn musician_remove(state: State<'_, AppState>, id: u32) -> CmdResult<()> {
    state.book.remove(id).map_err(msg)
}

/// Spec 060. Sustituye todos los enlaces entre escuchas.
#[tauri::command]
pub fn set_links(state: State<'_, AppState>, links: Vec<LinkDto>) -> CmdResult<()> {
    let links = links
        .into_iter()
        .map(LinkDto::parse)
        .collect::<CmdResult<Vec<_>>>()?;
    state.links.replace(&links).map_err(msg)?;
    state.book.set_locked(state.links.locked());
    Ok(())
}

/// Spec 060. `mute` deja los destinos en silencio antes de escribir.
#[tauri::command]
pub async fn copy_mix(
    state: State<'_, AppState>,
    from: Option<u8>,
    to: Vec<u8>,
    mute: bool,
) -> CmdResult<()> {
    let session = state.session().await?;
    let from = parse_source(from)?;
    let to = to
        .into_iter()
        .map(parse_bus)
        .collect::<CmdResult<Vec<_>>>()?;
    let technician = session.technician.lock().await;
    technician.copy(from, &to, mute).await.map_err(msg)
}

/// Spec 060. Apaga todos los envios de `buses`.
#[tauri::command]
pub async fn reset_mix(state: State<'_, AppState>, buses: Vec<u8>) -> CmdResult<()> {
    let session = state.session().await?;
    let buses = buses
        .into_iter()
        .map(parse_bus)
        .collect::<CmdResult<Vec<_>>>()?;
    let technician = session.technician.lock().await;
    technician.reset(&buses).await.map_err(msg)
}

/// Spec 101. El tecnico ha visto un aviso.
#[tauri::command]
pub fn notice_seen(state: State<'_, AppState>, id: u32) {
    state.book.seen(id);
}

/// Spec 077. Los canales que son del musico de un bus.
#[tauri::command]
pub fn musician_own(state: State<'_, AppState>, bus: u8, ids: Vec<String>) -> CmdResult<()> {
    let bus = BusId::new(bus).map_err(msg)?;
    let channels = ids
        .iter()
        .map(|id| parse_strip(id))
        .collect::<CmdResult<Vec<_>>>()?;
    state.book.set_own(bus, channels);
    Ok(())
}

/// Spec 076. Empieza a servir las escuchas.
#[tauri::command]
pub async fn server_start(app: AppHandle, state: State<'_, AppState>) -> CmdResult<ServerDto> {
    let mut server = state.server.lock().await;
    if let Some(running) = server.as_ref() {
        return server_dto(&state, running.port()).await;
    }
    let assets = AppAssets(app);
    if assets.get("index.html").is_none() {
        return Err("falta compilar la interfaz que se sirve: npm run build".to_owned());
    }
    let running = Server::start(
        PORT,
        Arc::new(state.slot.clone()),
        Box::new(assets),
        state.hub.clone(),
        Arc::clone(&state.book),
    )
    .await
    .map_err(msg)?;
    let dto = server_dto(&state, running.port()).await?;
    *server = Some(running);
    Ok(dto)
}

/// Spec 076. Deja de servir y echa a los moviles.
#[tauri::command]
pub async fn server_stop(state: State<'_, AppState>) -> CmdResult<()> {
    *state.server.lock().await = None;
    state.book.clear_notices();
    Ok(())
}

/// Spec 076. `null` = apagado.
#[tauri::command]
pub async fn server_status(state: State<'_, AppState>) -> CmdResult<Option<ServerDto>> {
    let port = state.server.lock().await.as_ref().map(Server::port);
    match port {
        Some(port) => server_dto(&state, port).await.map(Some),
        None => Ok(None),
    }
}
