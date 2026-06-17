use serde_json::json;
use tauri::AppHandle;

use crate::activity;
use crate::ai_provider::{
    self, AiProviderKeySetRequest, AiProviderKeyUnsetRequest, AiProviderStatusState,
};
use crate::error::AppError;
use crate::storage;
use crate::types::CommandResponse;

#[tauri::command]
pub fn ai_provider_status(
    app: AppHandle,
) -> Result<CommandResponse<AiProviderStatusState>, AppError> {
    let state = ai_provider::provider_status(&app)?;
    Ok(CommandResponse::read_only(state))
}

#[tauri::command]
pub fn ai_provider_key_set(
    app: AppHandle,
    request: AiProviderKeySetRequest,
) -> Result<CommandResponse<AiProviderStatusState>, AppError> {
    let profile_id = request.profile_id.clone();
    let state = ai_provider::set_stored_api_key(&app, request)?;
    record_key_activity(
        &app,
        "ai_provider_key_set",
        "AI provider key source updated.",
        &profile_id,
    )?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn ai_provider_key_unset(
    app: AppHandle,
    request: AiProviderKeyUnsetRequest,
) -> Result<CommandResponse<AiProviderStatusState>, AppError> {
    let profile_id = request.profile_id.clone();
    let state = ai_provider::unset_stored_api_key(&app, request)?;
    record_key_activity(
        &app,
        "ai_provider_key_unset",
        "AI provider key source removed.",
        &profile_id,
    )?;
    Ok(CommandResponse::local_write(state))
}

fn record_key_activity(
    app: &AppHandle,
    event_type: &str,
    message: &str,
    profile_id: &str,
) -> Result<(), AppError> {
    let conn = storage::open_app_database(app)?;
    activity::record_activity(
        &conn,
        event_type,
        message,
        json!({
            "providerProfileId": profile_id,
            "providerCall": false
        }),
    )
}
