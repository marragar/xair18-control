//! App Tauri: raiz de composicion.
//!
//! Aqui (y solo aqui) se construyen los adaptadores de `infra-*` y se
//! inyectan en los casos de uso. Los comandos son finos: DTO <-> dominio y
//! una llamada a un caso de uso (CLAUDE.md, regla 5).

mod commands;
mod desk_file;
mod dto;
mod hub;
mod server;
mod state;
mod update;

use state::AppState;
use tauri::{Emitter, Manager};

/// Nombre del evento que recibe el frontend con cada cambio del mezclador.
pub const MIXER_EVENT: &str = "mixer-event";
/// Evento con cada lectura de medidores (spec 030).
pub const METERS_EVENT: &str = "mixer-meters";
/// Spec 064. Los acoples que se oyen.
pub const FEEDBACK_EVENT: &str = "feedback";
/// Ha cambiado algo de los musicos: avisos o permisos (spec 101).
pub const MUSICIANS_EVENT: &str = "musicians-changed";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[allow(clippy::print_stderr)] // Si Tauri no arranca no hay otra forma de informar.
pub fn run() {
    let result = tauri::Builder::default()
        // Spec 102: avisos con la app en segundo plano.
        .plugin(tauri_plugin_notification::init())
        .manage(AppState::new())
        .setup(|app| {
            #[cfg(desktop)]
            app.handle()
                .plugin(tauri_plugin_updater::Builder::new().build())?;
            // Spec 160: los musicos de otras veces. Sin carpeta de datos, se
            // olvidan al cerrar.
            if let Ok(folder) = app.path().app_data_dir() {
                let book = &app.state::<AppState>().book;
                book.remember_in(folder.join("musicos.json"));
            }
            let handle = app.handle().clone();
            let mut changes = app.state::<AppState>().book.subscribe();
            tauri::async_runtime::spawn(async move {
                while changes.changed().await.is_ok() {
                    // Sin ventana escuchando no es un error.
                    let _ = handle.emit(MUSICIANS_EVENT, ());
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::discover_mixers,
            commands::find_mixer,
            commands::connect_mixer,
            commands::disconnect_mixer,
            commands::get_strips,
            commands::set_fader,
            commands::toggle_mute,
            commands::set_name,
            commands::set_color,
            commands::set_pan,
            commands::set_solo,
            commands::clear_solos,
            commands::set_gain,
            commands::set_groups,
            commands::run_steps,
            commands::listen_feedback,
            commands::cut_feedback,
            commands::restore_cut,
            commands::get_master_eq,
            commands::switch_master_eq,
            commands::set_master_eq,
            commands::propose_room_eq,
            commands::move_group,
            commands::set_group_mute,
            commands::set_group_solo,
            commands::set_phantom,
            commands::get_channel_sends,
            commands::get_bus_sends,
            commands::set_send_level,
            commands::set_send_tap,
            commands::watch_meters,
            commands::set_analyzer,
            commands::advise_gains,
            commands::get_surround,
            commands::place_surround,
            commands::get_params,
            commands::set_param,
            commands::set_param_position,
            commands::get_snapshots,
            commands::get_recall_scope,
            commands::set_recall_scope,
            commands::apply_scope_preset,
            commands::get_current_snapshot,
            commands::load_snapshot,
            commands::save_snapshot,
            commands::rename_snapshot,
            commands::delete_snapshot,
            commands::list_copies,
            commands::save_copy,
            commands::open_copy,
            commands::read_copy,
            commands::save_auto_copy,
            commands::get_journal,
            commands::check_copy,
            commands::apply_copy,
            commands::remember_desk,
            commands::get_differences,
            commands::restore_strips,
            commands::get_channel_fx_sends,
            commands::get_fx_sends,
            commands::set_fx_send_level,
            commands::set_fx_send_tap,
            commands::get_effects,
            commands::set_effect,
            commands::get_effect_params,
            commands::set_effect_param,
            commands::get_routes,
            commands::set_route,
            commands::set_stereo_link,
            commands::get_inserts,
            commands::set_insert_slot,
            commands::set_insert_on,
            commands::more_of_me,
            commands::set_links,
            commands::copy_mix,
            commands::reset_mix,
            commands::server_start,
            commands::server_stop,
            commands::server_status,
            commands::server_qr,
            commands::musician_rules,
            commands::musician_pause,
            commands::musician_remove,
            commands::musician_forget_all,
            commands::musician_own,
            commands::notice_seen,
            update::check_update,
            update::install_update,
        ])
        .run(tauri::generate_context!());

    if let Err(e) = result {
        eprintln!("error al arrancar xair-control: {e}");
        std::process::exit(1);
    }
}
