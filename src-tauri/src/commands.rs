//! Comandos Tauri. FINOS: convertir DTO <-> dominio y llamar a un caso de
//! uso. Nada de logica de negocio ni de OSC aqui (CLAUDE.md, regla 5).
//!
//! Los argumentos llegan desde JS en camelCase (`timeoutMs` -> `timeout_ms`).

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use tauri::{AppHandle, State};
use xair_domain::{ChannelId, Fader, INPUT_CHANNELS};
use xair_infra_osc::XAIR_PORT;

use crate::dto::{finite_db, ChannelStateDto, MixerInfoDto};
use crate::state::{AppState, Session};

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
    let session = Session::connect(app, SocketAddr::new(ip, XAIR_PORT), local)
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

/// Spec 002, RF-3.
#[tauri::command]
pub async fn get_input_channels(state: State<'_, AppState>) -> CmdResult<Vec<ChannelStateDto>> {
    let session = state.session().await?;
    let mut channels = Vec::with_capacity(INPUT_CHANNELS.into());
    for n in 1..=INPUT_CHANNELS {
        let channel = ChannelId::input(n).map_err(msg)?;
        let snapshot = session.get_state.execute(channel).await.map_err(msg)?;
        channels.push(ChannelStateDto::new(n, snapshot));
    }
    Ok(channels)
}

/// Spec 002, RF-4. Devuelve los dB resultantes (`null` = -inf) para que la UI
/// muestre el valor sin reimplementar la curva.
#[tauri::command]
pub async fn set_fader(
    state: State<'_, AppState>,
    channel: u8,
    value: f32,
) -> CmdResult<Option<f32>> {
    let session = state.session().await?;
    let channel = ChannelId::input(channel).map_err(msg)?;
    let fader = Fader::new(value).map_err(msg)?;
    session
        .set_fader
        .execute(channel, fader)
        .await
        .map_err(msg)?;
    Ok(finite_db(fader))
}

/// Spec 002, RF-5. Devuelve el nuevo estado `muted`.
#[tauri::command]
pub async fn toggle_mute(state: State<'_, AppState>, channel: u8) -> CmdResult<bool> {
    let session = state.session().await?;
    let channel = ChannelId::input(channel).map_err(msg)?;
    let mute = session.toggle_mute.execute(channel).await.map_err(msg)?;
    Ok(mute.is_muted())
}
