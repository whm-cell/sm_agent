use tauri::{AppHandle, Emitter};

use crate::error::AppError;
use crate::jobs::{
    self, JobCancelRequest, JobCancelState, JobHistoryRequest, JobHistoryState, JobItemRequest,
    JobItemsRequest, JobRunState,
};
use crate::storage;
use crate::types::CommandResponse;

#[tauri::command]
pub fn health_check(
    app: AppHandle,
    request: JobItemRequest,
) -> Result<CommandResponse<JobRunState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let event_app = app.clone();
    let state = jobs::run_health_checks_with_events(
        &conn,
        JobItemsRequest {
            item_ids: vec![request.item_id],
        },
        |event| {
            let _ = event_app.emit(jobs::JOB_EVENT_NAME, jobs::job_stream_event(event.clone()));
        },
    )?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn health_check_many(
    app: AppHandle,
    request: JobItemsRequest,
) -> Result<CommandResponse<JobRunState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let event_app = app.clone();
    let state = jobs::run_health_checks_with_events(&conn, request, |event| {
        let _ = event_app.emit(jobs::JOB_EVENT_NAME, jobs::job_stream_event(event.clone()));
    })?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn version_check(
    app: AppHandle,
    request: JobItemRequest,
) -> Result<CommandResponse<JobRunState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let event_app = app.clone();
    let state = jobs::run_version_checks_with_events(
        &conn,
        JobItemsRequest {
            item_ids: vec![request.item_id],
        },
        |event| {
            let _ = event_app.emit(jobs::JOB_EVENT_NAME, jobs::job_stream_event(event.clone()));
        },
    )?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn version_check_many(
    app: AppHandle,
    request: JobItemsRequest,
) -> Result<CommandResponse<JobRunState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let event_app = app.clone();
    let state = jobs::run_version_checks_with_events(&conn, request, |event| {
        let _ = event_app.emit(jobs::JOB_EVENT_NAME, jobs::job_stream_event(event.clone()));
    })?;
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

#[tauri::command]
pub fn jobs_history(
    app: AppHandle,
    request: JobHistoryRequest,
) -> Result<CommandResponse<JobHistoryState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = jobs::get_job_history(&conn, request)?;
    Ok(CommandResponse::read_only(state))
}
