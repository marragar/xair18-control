//! Aviso de actualizacion (spec 132). No tiene que ver con el mezclador: es el
//! plugin `updater` de Tauri contra las releases de GitHub. Sin clave publica
//! en `tauri.conf.json`, o compilando en modo depuracion, no hace nada.

use tauri::AppHandle;

use crate::dto::UpdateDto;

/// Si no hay internet (lo normal conectado a la mesa) se deja de esperar.
#[cfg(desktop)]
const CHECK_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// Con clave publica se puede comprobar la firma de lo que se descargue.
#[cfg(desktop)]
fn has_key(updater: Option<&serde_json::Value>) -> bool {
    updater
        .and_then(|config| config.get("pubkey"))
        .and_then(serde_json::Value::as_str)
        .is_some_and(|key| !key.is_empty())
}

#[cfg(desktop)]
fn enabled(app: &AppHandle) -> bool {
    !cfg!(debug_assertions) && has_key(app.config().plugins.0.get("updater"))
}

#[cfg(desktop)]
#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<UpdateDto, String> {
    use tauri_plugin_updater::UpdaterExt;

    let mut status = UpdateDto {
        current: app.package_info().version.to_string(),
        enabled: enabled(&app),
        available: None,
    };
    if status.enabled {
        let updater = app
            .updater_builder()
            .timeout(CHECK_TIMEOUT)
            .build()
            .map_err(|e| e.to_string())?;
        let found = updater.check().await.map_err(|e| e.to_string())?;
        status.available = found.map(|update| update.version);
    }
    Ok(status)
}

/// Descarga, comprueba la firma, instala y vuelve a abrir la app.
#[cfg(desktop)]
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    use tauri_plugin_updater::UpdaterExt;

    if !enabled(&app) {
        return Err("esta copia de la app no se puede actualizar sola".to_owned());
    }
    // Sin limite de tiempo: la descarga puede tardar.
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "ya tienes la ultima version".to_owned())?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;
    // En Windows el instalador ya ha cerrado la app; en el resto, hay que hacerlo.
    app.restart()
}

/// En movil actualiza la tienda o se instala a mano.
#[cfg(mobile)]
#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<UpdateDto, String> {
    Ok(UpdateDto {
        current: app.package_info().version.to_string(),
        enabled: false,
        available: None,
    })
}

#[cfg(mobile)]
#[tauri::command]
pub async fn install_update(_app: AppHandle) -> Result<(), String> {
    Err("esta copia de la app no se puede actualizar sola".to_owned())
}

#[cfg(all(test, desktop))]
mod tests {
    use super::has_key;
    use serde_json::json;

    #[test]
    fn updates_need_a_public_key() {
        assert!(!has_key(None));
        assert!(!has_key(Some(&json!({}))));
        assert!(!has_key(Some(&json!({ "pubkey": "" }))));
        assert!(has_key(Some(&json!({ "pubkey": "dW50cnVzdGVk" }))));
    }
}
