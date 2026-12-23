//! App Tauri: raiz de composicion.
//!
//! Aqui (y solo aqui) se construyen los adaptadores de `infra-*` y se
//! inyectan en los casos de uso. Los comandos son finos: DTO <-> dominio y
//! una llamada a un caso de uso (CLAUDE.md, regla 5).

mod commands;
mod desk_file;
mod dto;
mod state;

use state::AppState;

/// Nombre del evento que recibe el frontend con cada cambio del mezclador.
pub const MIXER_EVENT: &str = "mixer-event";
/// Evento con cada lectura de medidores (spec 030).
pub const METERS_EVENT: &str = "mixer-meters";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[allow(clippy::print_stderr)] // Si Tauri no arranca no hay otra forma de informar.
pub fn run() {
    let result = tauri::Builder::default()
        .manage(AppState::new())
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
            commands::set_phantom,
            commands::get_channel_sends,
            commands::get_bus_sends,
            commands::set_send_level,
            commands::set_send_tap,
            commands::watch_meters,
            commands::get_params,
            commands::set_param,
            commands::set_param_position,
            commands::get_snapshots,
            commands::get_current_snapshot,
            commands::load_snapshot,
            commands::save_snapshot,
            commands::rename_snapshot,
            commands::delete_snapshot,
            commands::list_copies,
            commands::save_copy,
            commands::open_copy,
            commands::check_copy,
            commands::apply_copy,
            commands::remember_desk,
            commands::get_differences,
            commands::restore_strips,
        ])
        .run(tauri::generate_context!());

    if let Err(e) = result {
        eprintln!("error al arrancar xair-control: {e}");
        std::process::exit(1);
    }
}
