use tauri::AppHandle;

use crate::ai_explain::{
    self, AiExplainMaterialRequest, AiExplainMaterialState, AiExplainRequest, AiExplainRunState,
    AiExplanationGetRequest, AiExplanationState, AiProviderRuntime,
};
use crate::ai_provider;
use crate::error::AppError;
use crate::settings;
use crate::storage;
use crate::types::CommandResponse;

#[tauri::command]
pub fn ai_explain_material(
    app: AppHandle,
    request: AiExplainMaterialRequest,
) -> Result<CommandResponse<AiExplainMaterialState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = ai_explain::build_ai_explain_material_with_secrets(
        &conn,
        request,
        ai_provider::secret_status(&app),
    )?;
    Ok(CommandResponse::read_only(state))
}

#[tauri::command]
pub fn ai_explain(
    app: AppHandle,
    request: AiExplainRequest,
) -> Result<CommandResponse<AiExplainRunState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let secrets = ai_provider::secret_status(&app);
    let settings_state = settings::load_state_or_fail_closed_with_secrets(&conn, secrets.clone());
    let uses_external_provider = request.allow_provider_call.unwrap_or(false)
        && settings_state.settings.ai_explain_enabled
        && settings_state.settings.network_enabled
        && secrets.ai_provider_key_configured;

    if uses_external_provider {
        let profile = ai_provider::default_profile();
        let resolved_key = ai_provider::resolve_api_key(&app, &profile)?;
        let transport = ai_provider::ReqwestAiProviderTransport;
        let state = ai_explain::run_ai_explain_with_provider_runtime(
            &conn,
            request,
            secrets,
            AiProviderRuntime {
                profile,
                api_key: &resolved_key.key,
                transport: &transport,
            },
        )?;
        Ok(CommandResponse::network(state))
    } else {
        let state = ai_explain::run_ai_explain_with_secrets(&conn, request, secrets)?;
        Ok(CommandResponse::local_write(state))
    }
}

#[tauri::command]
pub fn ai_explanation_get(
    app: AppHandle,
    request: AiExplanationGetRequest,
) -> Result<CommandResponse<AiExplanationState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = ai_explain::get_ai_explanation(&conn, request)?;
    Ok(CommandResponse::read_only(state))
}
