use tauri::AppHandle;

use crate::activity;
use crate::error::AppError;
use crate::storage;
use crate::types::{ActivitySummary, CommandResponse};

#[tauri::command]
pub fn activity_list(app: AppHandle) -> Result<CommandResponse<Vec<ActivitySummary>>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = activity::list_activity(&conn)?;
    Ok(CommandResponse::read_only(state))
}
