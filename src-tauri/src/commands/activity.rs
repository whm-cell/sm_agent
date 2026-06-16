use tauri::AppHandle;

use crate::activity::{self, ActivityGetRequest};
use crate::error::AppError;
use crate::jobs::JobDetailState;
use crate::storage;
use crate::types::{ActivitySummary, CommandResponse};

#[tauri::command]
pub fn activity_list(app: AppHandle) -> Result<CommandResponse<Vec<ActivitySummary>>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = activity::list_activity(&conn)?;
    Ok(CommandResponse::read_only(state))
}

#[tauri::command]
pub fn activity_get(
    app: AppHandle,
    request: ActivityGetRequest,
) -> Result<CommandResponse<JobDetailState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = activity::get_activity_job(&conn, request)?;
    Ok(CommandResponse::read_only(state))
}
