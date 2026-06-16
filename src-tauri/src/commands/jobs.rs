use tauri::AppHandle;

use crate::error::AppError;
use crate::jobs::{
    self, JobCancelRequest, JobCancelState, JobItemRequest, JobItemsRequest, JobRunState,
};
use crate::storage;
use crate::types::CommandResponse;

#[tauri::command]
pub fn health_check(
    app: AppHandle,
    request: JobItemRequest,
) -> Result<CommandResponse<JobRunState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = jobs::run_health_check(&conn, request)?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn health_check_many(
    app: AppHandle,
    request: JobItemsRequest,
) -> Result<CommandResponse<JobRunState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = jobs::run_health_checks(&conn, request)?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn version_check(
    app: AppHandle,
    request: JobItemRequest,
) -> Result<CommandResponse<JobRunState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = jobs::run_version_check(&conn, request)?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn version_check_many(
    app: AppHandle,
    request: JobItemsRequest,
) -> Result<CommandResponse<JobRunState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = jobs::run_version_checks(&conn, request)?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn jobs_cancel(
    app: AppHandle,
    request: JobCancelRequest,
) -> Result<CommandResponse<JobCancelState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = jobs::cancel_job(&conn, request)?;
    Ok(CommandResponse::local_write(state))
}
