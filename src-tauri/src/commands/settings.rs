use tauri::AppHandle;

use crate::ai_provider;
use crate::error::AppError;
use crate::settings::{self, SettingsState, SettingsUpdateRequest};
use crate::storage;
use crate::types::CommandResponse;

#[tauri::command]
pub fn settings_get(app: AppHandle) -> Result<CommandResponse<SettingsState>, AppError> {
    match storage::open_app_database(&app) {
        Ok(conn) => Ok(CommandResponse::read_only(
            settings::load_state_or_fail_closed_with_secrets(
                &conn,
                ai_provider::secret_status(&app),
            ),
        )),
        Err(_) => Ok(CommandResponse::read_only(SettingsState::fail_closed(
            "Local settings are unavailable; network and AI are disabled.",
        ))),
    }
}

#[tauri::command]
pub fn settings_update(
    app: AppHandle,
    request: SettingsUpdateRequest,
) -> Result<CommandResponse<SettingsState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    settings::update_settings(&conn, request)?;
    let state = settings::load_state_with_secrets(&conn, ai_provider::secret_status(&app))?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn settings_reset(app: AppHandle) -> Result<CommandResponse<SettingsState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    settings::reset_settings(&conn)?;
    let state = settings::load_state_with_secrets(&conn, ai_provider::secret_status(&app))?;
    Ok(CommandResponse::local_write(state))
}
