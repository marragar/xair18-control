//! Comandos Tauri. FINOS: convertir DTO <-> dominio y llamar a un caso de
//! uso. Nada de logica de negocio ni de OSC aqui (CLAUDE.md, regla 5).
//!
//! Los argumentos llegan desde JS en camelCase (`timeoutMs` -> `timeout_ms`).

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use qrcode::render::svg;
use qrcode::QrCode;
use tauri::{AppHandle, Manager, State};
use xair_application::{CutOutcome, Grant, ScopeEdit, Speakers, Touched};
use xair_domain::{
    room_proposal, BusId, ChannelId, Depth, Fader, FxId, Gain, Mute, Output, Pan, Param,
    ParamBlock, Route, Setting, SnapshotId, SnapshotName, TargetCurve,
};
use xair_infra_osc::XAIR_PORT;

use crate::desk_file::{self, CopyFolder};
use crate::dto::{
    finite_db, parse_block, parse_bus, parse_group, parse_output_kind, parse_param,
    parse_param_block, parse_scope_item, parse_scope_preset, parse_source, parse_strip,
    parse_strips, strip_id, AppliedDto, BusLevelDto, ChannelStateDto, CopiesDto, CopySummaryDto,
    CutDto, DeviceDto, DifferenceDto, DoneDto, EffectDto, FxParamDto, FxSendDto, GainAdviceDto,
    GainReadingDto, GroupDto, InsertDto, InviteDto, LinkDto, MasterEqDto, MixerInfoDto, NoticeDto,
    NudgeDto, ParamValueDto, RanDto, RecallScopeDto, RecordDto, RoomProposalDto, RouteDto,
    SceneDto, ScopeResultDto, SendDto, SentGainDto, ServerDto, SettingDto, StepDto, SurroundDto,
};
use crate::server::{local_addresses, Assets, DeviceInfo, Kind, Server, PORT};
use crate::state::{now, AppAssets, AppState, Session};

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
        &state.groups,
        &state.journal,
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
    gesture: u32,
) -> CmdResult<Option<f32>> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let fader = Fader::new(value).map_err(msg)?;
    // Por aqui, para que las escuchas que siguen a la principal y los grupos se enteren.
    session
        .technician
        .lock()
        .await
        .set_fader(channel, fader, gesture)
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
    let technician = session.technician.lock().await;
    technician.follow_mute(channel, mute).await.map_err(msg)?;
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
    let pan = Pan::new(value).map_err(msg)?;
    let technician = session.technician.lock().await;
    technician.set_pan(channel, pan).await.map_err(msg)
}

/// Spec 014.
#[tauri::command]
pub async fn set_solo(state: State<'_, AppState>, id: String, on: bool) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    session.set_solo.execute(channel, on).await.map_err(msg)?;
    let technician = session.technician.lock().await;
    technician.follow_solo(channel, on).await.map_err(msg)
}

/// Spec 014.
#[tauri::command]
pub async fn clear_solos(state: State<'_, AppState>) -> CmdResult<()> {
    let session = state.session().await?;
    session.clear_solos.execute().await.map_err(msg)
}

/// Specs 015 y 059. Devuelve la ganancia enviada, redondeada al paso de la mesa.
/// Con `assist`, mueve lo que depende de ella para que la mezcla suene igual.
#[tauri::command]
pub async fn set_gain(
    state: State<'_, AppState>,
    id: String,
    db: f32,
    assist: bool,
) -> CmdResult<SentGainDto> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    if !assist {
        let gain = session.set_gain.execute(channel, db).await.map_err(msg)?;
        return Ok(SentGainDto {
            db: gain.db(),
            short: false,
        });
    }
    // Que no se crucen con un fader o un envio que se este moviendo.
    let _faders = session.technician.lock().await;
    let sent = session
        .assisted_gain
        .execute(channel, db)
        .await
        .map_err(msg)?;
    Ok(SentGainDto {
        db: sent.gain.db(),
        short: sent.short,
    })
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
    gesture: u32,
) -> CmdResult<Option<f32>> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let bus = BusId::new(bus).map_err(msg)?;
    let level = Fader::new(value).map_err(msg)?;
    session
        .technician
        .lock()
        .await
        .set_send(channel, bus, level, gesture)
        .await
        .map_err(msg)?;
    Ok(finite_db(level))
}

fn parse_speakers(front: u8, rear: u8) -> CmdResult<Speakers> {
    let bus = |n| BusId::new(n).map_err(msg);
    Speakers::new(bus(front)?, bus(rear)?).map_err(msg)
}

/// Spec 066. `front` y `rear` son el bus impar de cada pareja.
#[tauri::command]
pub async fn get_surround(
    state: State<'_, AppState>,
    id: String,
    front: u8,
    rear: u8,
) -> CmdResult<SurroundDto> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let speakers = parse_speakers(front, rear)?;
    let read = session.surround.read(channel, speakers).await;
    Ok(read.map_err(msg)?.into())
}

/// Spec 066.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn place_surround(
    state: State<'_, AppState>,
    id: String,
    front: u8,
    rear: u8,
    x: f32,
    depth: f32,
    level_db: f32,
    gesture: u32,
) -> CmdResult<Vec<BusLevelDto>> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let speakers = parse_speakers(front, rear)?;
    let x = Pan::new(x).map_err(msg)?;
    let depth = Depth {
        level_db,
        front: depth,
    };
    let technician = session.technician.lock().await;
    let written = session
        .surround
        .place(&technician, channel, speakers, x, depth, gesture)
        .await
        .map_err(msg)?;
    Ok(written
        .into_iter()
        .map(|(bus, level)| BusLevelDto {
            bus: bus.number(),
            level: level.value(),
            db: finite_db(level),
        })
        .collect())
}

/// Spec 078. Que hacer con la ganancia de cada canal segun su pico.
#[tauri::command]
pub fn advise_gains(readings: Vec<GainReadingDto>) -> CmdResult<Vec<GainAdviceDto>> {
    readings
        .into_iter()
        .map(|r| {
            let gain = Gain::from_db(r.gain).map_err(msg)?;
            Ok(GainAdviceDto::new(r.id, gain.advise(r.peak)))
        })
        .collect()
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

/// Spec 075. La tira que analiza el espectro.
#[tauri::command]
pub async fn set_analyzer(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    session.analyze_strip.execute(channel).await.map_err(msg)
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
    let technician = session.technician.lock().await;
    technician
        .follow_param(channel, setting)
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
    let technician = session.technician.lock().await;
    technician
        .follow_param(channel, setting)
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

/// Spec 045. Que recupera la escena. `null` si la mesa no lo dice.
#[tauri::command]
pub async fn get_recall_scope(
    state: State<'_, AppState>,
    number: u8,
) -> CmdResult<Option<RecallScopeDto>> {
    let session = state.session().await?;
    let id = SnapshotId::new(number).map_err(msg)?;
    let scope = session.get_recall_scope.execute(id).await.map_err(msg)?;
    Ok(scope.map(RecallScopeDto::from))
}

/// Spec 045. Incluye o deja fuera una parte.
#[tauri::command]
pub async fn set_recall_scope(
    state: State<'_, AppState>,
    number: u8,
    item: String,
    on: bool,
) -> CmdResult<ScopeResultDto> {
    let edit = ScopeEdit::Item(parse_scope_item(&item)?, on);
    edit_scope(&state, number, edit).await
}

/// Spec 045. «Todo», «Sin tocar escuchas» o «Solo niveles».
#[tauri::command]
pub async fn apply_scope_preset(
    state: State<'_, AppState>,
    number: u8,
    preset: String,
) -> CmdResult<ScopeResultDto> {
    let edit = ScopeEdit::Preset(parse_scope_preset(&preset)?);
    edit_scope(&state, number, edit).await
}

async fn edit_scope(state: &AppState, number: u8, edit: ScopeEdit) -> CmdResult<ScopeResultDto> {
    let session = state.session().await?;
    let id = SnapshotId::new(number).map_err(msg)?;
    let (wanted, left) = session
        .set_recall_scope
        .execute(id, edit)
        .await
        .map_err(msg)?;
    Ok(ScopeResultDto {
        confirmed: left == Some(wanted),
        scope: left.map(RecallScopeDto::from),
    })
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
    let saved = session
        .save_snapshot
        .execute(id, name.clone())
        .await
        .map_err(msg)?;
    if saved == name {
        state.journal.note(Touched::SceneSaved(id));
    }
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
        auto: folder.auto().list()?,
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
pub async fn open_copy(app: AppHandle, name: String, auto: bool) -> CmdResult<String> {
    let folder = copy_folder(&app)?;
    if auto {
        folder.auto().read(&name)
    } else {
        folder.read(&name)
    }
}

/// Spec 086. La mesa de ahora, en el formato de las copias. No escribe nada.
#[tauri::command]
pub async fn read_copy(state: State<'_, AppState>) -> CmdResult<String> {
    let session = state.session().await?;
    let reading = session.read_desk.execute().await.map_err(msg)?;
    desk_file::encode(&reading.desk)
}

/// Spec 086. Devuelve si se ha guardado: no si es igual que la ultima.
#[tauri::command]
pub async fn save_auto_copy(app: AppHandle, content: String) -> CmdResult<bool> {
    copy_folder(&app)?.auto().write_auto(&content, now())
}

/// Spec 086. Quien ha tocado que, lo mas nuevo primero.
#[tauri::command]
pub async fn get_journal(state: State<'_, AppState>) -> CmdResult<Vec<RecordDto>> {
    Ok(state
        .journal
        .lock()
        .records()
        .map(RecordDto::from)
        .collect())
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
    if applied.changed > 0 {
        state.journal.note(Touched::CopyRestored);
    }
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
    let groups: Vec<_> = ids
        .iter()
        .map(|id| parse_group(id))
        .collect::<CmdResult<_>>()?;
    let strips = groups.len();
    let applied = session.compare_desk.restore(groups).await.map_err(msg)?;
    if applied.changed > 0 {
        state.journal.note(Touched::Returned(strips));
    }
    Ok(applied.into())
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
    gesture: u32,
) -> CmdResult<Option<f32>> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let fx = FxId::new(fx).map_err(msg)?;
    let level = Fader::new(value).map_err(msg)?;
    let technician = session.technician.lock().await;
    technician
        .set_fx_send(channel, fx, level, gesture)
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

/// Spec 055. `kind`: `aux` o `main`.
#[tauri::command]
pub async fn get_routes(state: State<'_, AppState>, kind: String) -> CmdResult<Vec<RouteDto>> {
    let session = state.session().await?;
    let kind = parse_output_kind(&kind)?;
    let routes = session.get_routes.execute(kind).await.map_err(msg)?;
    Ok(routes.into_iter().map(RouteDto::from).collect())
}

/// Spec 055. `source` es el indice en la lista de ese tipo de salida.
#[tauri::command]
pub async fn set_route(
    state: State<'_, AppState>,
    kind: String,
    number: u8,
    source: u8,
) -> CmdResult<RouteDto> {
    let session = state.session().await?;
    let output = Output::new(parse_output_kind(&kind)?, number).map_err(msg)?;
    let route = Route::new(output, source).map_err(msg)?;
    session.set_route.execute(route).await.map_err(msg)?;
    Ok(route.into())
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
        joined: device.joined,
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
    state.book.set_rules(id, master, ceiling)
}

#[tauri::command]
pub fn musician_pause(state: State<'_, AppState>, id: u32, paused: bool) -> CmdResult<()> {
    state.book.set_paused(id, paused)
}

#[tauri::command]
pub fn musician_remove(state: State<'_, AppState>, id: u32) -> CmdResult<()> {
    state.book.remove(id)
}

/// Spec 160. Quita el acceso a todos y cambia las invitaciones.
#[tauri::command]
pub fn musician_forget_all(state: State<'_, AppState>) -> CmdResult<()> {
    state.book.forget_all()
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
    technician
        .technician()
        .copy(from, &to, mute)
        .await
        .map_err(msg)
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
    technician.technician().reset(&buses).await.map_err(msg)
}

/// Spec 061. Sustituye todos los grupos, incluido el temporal de «elegir varios».
#[tauri::command]
pub fn set_groups(state: State<'_, AppState>, groups: Vec<GroupDto>) -> CmdResult<()> {
    let groups = groups
        .into_iter()
        .map(GroupDto::parse)
        .collect::<CmdResult<Vec<_>>>()?;
    state.groups.replace(groups);
    Ok(())
}

/// Spec 061. El fader de un grupo pasa de `from` a `to`.
#[tauri::command]
pub async fn move_group(
    state: State<'_, AppState>,
    group: u32,
    ids: Vec<String>,
    from: f32,
    to: f32,
    gesture: u32,
) -> CmdResult<Option<f32>> {
    let session = state.session().await?;
    let members = parse_strips(&ids)?;
    let from = Fader::new(from).map_err(msg)?;
    let to = Fader::new(to).map_err(msg)?;
    let technician = session.technician.lock().await;
    technician
        .move_group(group, &members, from, to, gesture)
        .await
        .map_err(msg)?;
    Ok(finite_db(to))
}

/// Spec 061.
#[tauri::command]
pub async fn set_group_mute(
    state: State<'_, AppState>,
    ids: Vec<String>,
    muted: bool,
) -> CmdResult<()> {
    let session = state.session().await?;
    let members = parse_strips(&ids)?;
    let mute = if muted { Mute::MUTED } else { Mute::UNMUTED };
    let technician = session.technician.lock().await;
    technician.set_mutes(&members, mute).await.map_err(msg)
}

/// Spec 061.
#[tauri::command]
pub async fn set_group_solo(
    state: State<'_, AppState>,
    ids: Vec<String>,
    on: bool,
) -> CmdResult<()> {
    let session = state.session().await?;
    let members = parse_strips(&ids)?;
    let technician = session.technician.lock().await;
    technician.set_solos(&members, on).await.map_err(msg)
}

/// Spec 063.
#[tauri::command]
pub async fn run_steps(state: State<'_, AppState>, steps: Vec<StepDto>) -> CmdResult<RanDto> {
    let session = state.session().await?;
    let steps = steps
        .into_iter()
        .map(StepDto::parse)
        .collect::<CmdResult<Vec<_>>>()?;
    // Que no se crucen con un fader que se este moviendo.
    let _faders = session.technician.lock().await;
    let ran = session.macros.run(&steps).await;
    Ok(RanDto {
        done: ran
            .done
            .into_iter()
            .map(|d| DoneDto {
                before: d.before.into(),
                after: d.after.into(),
            })
            .collect(),
        failed: ran.failed.map(msg),
    })
}

/// Spec 064. `None` deja de escuchar.
#[tauri::command]
pub async fn listen_feedback(state: State<'_, AppState>, id: Option<String>) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = id.as_deref().map(parse_strip).transpose()?;
    session.feedback_watch.listen(channel).await.map_err(msg)
}

/// Spec 064.
#[tauri::command]
pub async fn cut_feedback(
    state: State<'_, AppState>,
    id: String,
    hz: f32,
    max_db: f32,
) -> CmdResult<CutDto> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let outcome = session
        .feedback_cut
        .execute(channel, hz, max_db)
        .await
        .map_err(msg)?;
    if let CutOutcome::Done(cut) = outcome {
        let block = match cut.gain {
            Param::GeqGain(_) => ParamBlock::Geq,
            _ => ParamBlock::Eq,
        };
        state.journal.note(Touched::Block(cut.channel, block));
    }
    Ok(outcome.into())
}

/// Spec 064. Deshace un corte: no arrastra a los grupos.
#[tauri::command]
pub async fn restore_cut(
    state: State<'_, AppState>,
    id: String,
    param: String,
    value: f32,
) -> CmdResult<()> {
    let session = state.session().await?;
    let channel = parse_strip(&id)?;
    let setting = Setting::new(parse_param(channel, &param)?, value).map_err(msg)?;
    session
        .feedback_cut
        .restore(channel, setting)
        .await
        .map_err(msg)
}

/// Spec 065.
#[tauri::command]
pub async fn get_master_eq(state: State<'_, AppState>) -> CmdResult<MasterEqDto> {
    let session = state.session().await?;
    session.room.read().await.map(Into::into).map_err(msg)
}

/// Spec 065. Se quita para medir sin el.
#[tauri::command]
pub async fn switch_master_eq(state: State<'_, AppState>, on: bool) -> CmdResult<()> {
    let session = state.session().await?;
    session.room.switch(on).await.map_err(msg)
}

/// Spec 065.
#[tauri::command]
pub async fn set_master_eq(state: State<'_, AppState>, eq: MasterEqDto) -> CmdResult<()> {
    let session = state.session().await?;
    session.room.write_all(&eq.into()).await.map_err(msg)?;
    state
        .journal
        .note(Touched::Block(ChannelId::main(), ParamBlock::Geq));
    Ok(())
}

/// Spec 065. `floor` es el analizador en silencio y `noise` con el ruido.
#[tauri::command]
pub fn propose_room_eq(floor: Vec<f32>, noise: Vec<f32>, warm: bool) -> CmdResult<RoomProposalDto> {
    let target = if warm {
        TargetCurve::Warm
    } else {
        TargetCurve::Flat
    };
    room_proposal(&floor, &noise, target)
        .map(Into::into)
        .ok_or_else(|| "No se oye el ruido por encima del fondo.".to_owned())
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
