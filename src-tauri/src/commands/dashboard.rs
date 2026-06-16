use tauri::AppHandle;

use crate::dashboard;
use crate::error::AppError;
use crate::storage;
use crate::types::{CommandResponse, DashboardSummary};

#[tauri::command]
pub fn dashboard_summary(app: AppHandle) -> Result<CommandResponse<DashboardSummary>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let summary = dashboard::load_dashboard_summary(&conn)?;
    Ok(CommandResponse::read_only(summary))
}
