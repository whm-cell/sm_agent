use tauri::AppHandle;

use crate::ai_explain::{
    self, AiExplainMaterialRequest, AiExplainMaterialState, AiExplainRequest, AiExplainRunState,
    AiExplanationGetRequest, AiExplanationState,
};
use crate::ai_provider;
use crate::error::AppError;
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
    let state =
        ai_explain::run_ai_explain_with_secrets(&conn, request, ai_provider::secret_status(&app))?;
    Ok(CommandResponse::local_write(state))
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
