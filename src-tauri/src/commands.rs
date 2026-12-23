//! Comandos Tauri. FINOS: convertir DTO <-> dominio y llamar a un caso de
//! uso. Nada de logica de negocio ni de OSC aqui (CLAUDE.md, regla 5).
//!
//! Los argumentos llegan desde JS en camelCase (`timeoutMs` -> `timeout_ms`).

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use tauri::{AppHandle, Manager, State};
use xair_domain::{BusId, Fader, Setting, SnapshotId, SnapshotName};
use xair_infra_osc::XAIR_PORT;

use crate::desk_file::{self, CopyFolder};
use crate::dto::{
    finite_db, parse_block, parse_param, parse_param_block, parse_strip, strip_id, AppliedDto,
    ChannelStateDto, CopiesDto, CopySummaryDto, DifferenceDto, MixerInfoDto, SceneDto, SendDto,
    SettingDto,
};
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
    session
        .set_fader
        .execute(channel, fader)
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
        .set_send_level
        .execute(channel, bus, level)
        .await
        .map_err(msg)?;
    Ok(finite_db(level))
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

/// Spec 030. Bloques de medidores que se quieren recibir; sustituye a los
/// anteriores.
#[tauri::command]
pub async fn watch_meters(state: State<'_, AppState>, blocks: Vec<String>) -> CmdResult<()> {
    let session = state.session().await?;
    let blocks = blocks
        .iter()
        .map(|id| parse_block(id))
        .collect::<CmdResult<_>>()?;
    session.watch_meters.execute(blocks).await.map_err(msg)
}

/// Spec 022. Los parametros de un bloque de la tira.
#[tauri::command]
pub async fn get_params(
    state: State<'_, AppState>,
    id: String,
    block: String,
) -> CmdResult<Vec<SettingDto>> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let block = parse_param_block(&block)?;
    let settings = session
        .get_params
        .execute(channel, block)
        .await
        .map_err(msg)?;
    Ok(settings.into_iter().map(SettingDto::from).collect())
}

/// Spec 022. `value` en la unidad del parametro. Devuelve lo que se ha enviado,
/// redondeado al paso de la mesa.
#[tauri::command]
pub async fn set_param(
    state: State<'_, AppState>,
    id: String,
    param: String,
    value: f32,
) -> CmdResult<SettingDto> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let setting = Setting::new(parse_param(channel, &param)?, value).map_err(msg)?;
    session
        .set_param
        .execute(channel, setting)
        .await
        .map_err(msg)?;
    Ok(setting.into())
}

/// Spec 022. Como `set_param`, con la posicion `0.0..=1.0` del control.
#[tauri::command]
pub async fn set_param_position(
    state: State<'_, AppState>,
    id: String,
    param: String,
    position: f32,
) -> CmdResult<SettingDto> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let setting = Setting::at(parse_param(channel, &param)?, position).map_err(msg)?;
    session
        .set_param
        .execute(channel, setting)
        .await
        .map_err(msg)?;
    Ok(setting.into())
}

/// Spec 043. Los 64 huecos de escena.
#[tauri::command]
pub async fn get_snapshots(state: State<'_, AppState>) -> CmdResult<Vec<SceneDto>> {
    let session = state.session().await?;
    let snapshots = session.get_snapshots.execute().await.map_err(msg)?;
    Ok(snapshots.into_iter().map(SceneDto::from).collect())
}

/// Spec 043. La ultima escena cargada o guardada.
#[tauri::command]
pub async fn get_current_snapshot(state: State<'_, AppState>) -> CmdResult<Option<SceneDto>> {
    let session = state.session().await?;
    let current = session.get_current_snapshot.execute().await.map_err(msg)?;
    Ok(current.map(SceneDto::from))
}

/// Spec 043. Cambia el estado entero de la mesa: despues hay que releerla.
#[tauri::command]
pub async fn load_snapshot(state: State<'_, AppState>, number: u8) -> CmdResult<()> {
    let session = state.session().await?;
    let id = SnapshotId::new(number).map_err(msg)?;
    session.load_snapshot.execute(id).await.map_err(msg)
}

/// Spec 043. Devuelve el nombre que ha quedado en el hueco.
#[tauri::command]
pub async fn save_snapshot(
    state: State<'_, AppState>,
    number: u8,
    name: String,
) -> CmdResult<String> {
    let session = state.session().await?;
    let id = SnapshotId::new(number).map_err(msg)?;
    let name = SnapshotName::new(name).map_err(msg)?;
    let saved = session.save_snapshot.execute(id, name).await.map_err(msg)?;
    Ok(saved.as_str().to_owned())
}

/// Spec 044. Devuelve el nombre que ha quedado.
#[tauri::command]
pub async fn rename_snapshot(
    state: State<'_, AppState>,
    number: u8,
    name: String,
) -> CmdResult<String> {
    let session = state.session().await?;
    let id = SnapshotId::new(number).map_err(msg)?;
    let name = SnapshotName::new(name).map_err(msg)?;
    let left = session
        .rename_snapshot
        .execute(id, name)
        .await
        .map_err(msg)?;
    Ok(left.as_str().to_owned())
}

/// Spec 044. Devuelve el nombre que ha quedado: vacio si se ha borrado.
#[tauri::command]
pub async fn delete_snapshot(state: State<'_, AppState>, number: u8) -> CmdResult<String> {
    let session = state.session().await?;
    let id = SnapshotId::new(number).map_err(msg)?;
    let left = session.delete_snapshot.execute(id).await.map_err(msg)?;
    Ok(left.as_str().to_owned())
}

/// `Documentos/xair-control`. Sin carpeta de documentos, la de datos de la app.
fn copy_folder(app: &AppHandle) -> CmdResult<CopyFolder> {
    let paths = app.path();
    let base = paths
        .document_dir()
        .map(|dir| dir.join("xair-control"))
        .or_else(|_| paths.app_data_dir().map(|dir| dir.join("copias")))
        .map_err(msg)?;
    Ok(CopyFolder::new(base))
}

/// Spec 046. Las copias guardadas en este dispositivo.
#[tauri::command]
pub async fn list_copies(app: AppHandle) -> CmdResult<CopiesDto> {
    let folder = copy_folder(&app)?;
    Ok(CopiesDto {
        folder: folder.path().display().to_string(),
        files: folder.list()?,
    })
}

/// Spec 046. Lee la mesa entera y la guarda en un archivo. Devuelve cuantos
/// valores no ha contestado la mesa.
#[tauri::command]
pub async fn save_copy(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    overwrite: bool,
) -> CmdResult<usize> {
    let folder = copy_folder(&app)?;
    folder.check_new(&name, overwrite)?;
    let session = state.session().await?;
    let reading = session.read_desk.execute().await.map_err(msg)?;
    folder.write(&name, &desk_file::encode(&reading.desk)?)?;
    Ok(reading.missing)
}

/// Spec 046. El contenido de una copia de la carpeta.
#[tauri::command]
pub async fn open_copy(app: AppHandle, name: String) -> CmdResult<String> {
    copy_folder(&app)?.read(&name)
}

/// Spec 046. Comprueba una copia entera sin tocar la mesa.
#[tauri::command]
pub async fn check_copy(content: String) -> CmdResult<CopySummaryDto> {
    Ok(CopySummaryDto::from(&desk_file::decode(&content)?))
}

/// Spec 046. Deja la mesa como en la copia: despues hay que releerla.
#[tauri::command]
pub async fn apply_copy(state: State<'_, AppState>, content: String) -> CmdResult<AppliedDto> {
    let desk = desk_file::decode(&content)?;
    let session = state.session().await?;
    let applied = session.apply_desk.execute(&desk).await.map_err(msg)?;
    Ok(applied.into())
}

/// Spec 085. El estado de ahora pasa a ser la referencia. Devuelve cuantos
/// valores no ha contestado la mesa.
#[tauri::command]
pub async fn remember_desk(state: State<'_, AppState>) -> CmdResult<usize> {
    let session = state.session().await?;
    session.compare_desk.remember().await.map_err(msg)
}

/// Spec 085. Lo que ha cambiado desde la referencia.
#[tauri::command]
pub async fn get_differences(state: State<'_, AppState>) -> CmdResult<Vec<DifferenceDto>> {
    let session = state.session().await?;
    let changes = session.compare_desk.differences().await.map_err(msg)?;
    Ok(changes.iter().map(DifferenceDto::from).collect())
}

/// Spec 085. Devuelve esas tiras a la referencia: despues hay que releerlas.
#[tauri::command]
pub async fn restore_strips(state: State<'_, AppState>, ids: Vec<String>) -> CmdResult<AppliedDto> {
    let session = state.session().await?;
    let channels = ids
        .iter()
        .map(|id| parse_strip(id))
        .collect::<CmdResult<_>>()?;
    let applied = session.compare_desk.restore(channels).await.map_err(msg)?;
    Ok(applied.into())
}
