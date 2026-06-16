use tauri::AppHandle;

use crate::adapters::{self, SourceSyncRequest, SourceSyncState};
use crate::error::AppError;
use crate::sources::{
    self, SourceCreateRequest, SourceDeleteRequest, SourceUpdateRequest, SourcesState,
};
use crate::storage;
use crate::types::CommandResponse;

#[tauri::command]
pub fn sources_list(app: AppHandle) -> Result<CommandResponse<SourcesState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = sources::list_sources(&conn)?;
    Ok(CommandResponse::read_only(state))
}

#[tauri::command]
pub fn sources_seed_defaults(app: AppHandle) -> Result<CommandResponse<SourcesState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = sources::seed_default_sources(&conn)?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn sources_create(
    app: AppHandle,
    request: SourceCreateRequest,
) -> Result<CommandResponse<SourcesState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = sources::create_source(&conn, request)?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn sources_update(
    app: AppHandle,
    request: SourceUpdateRequest,
) -> Result<CommandResponse<SourcesState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = sources::update_source(&conn, request)?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn sources_sync(
    app: AppHandle,
    request: SourceSyncRequest,
) -> Result<CommandResponse<SourceSyncState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let uses_network = adapters::source_sync_uses_network(&conn, &request.source_id)?;
    let state = adapters::sync_source(&conn, request)?;
    if uses_network {
        Ok(CommandResponse::network(state))
    } else {
        Ok(CommandResponse::local_write(state))
    }
}

#[tauri::command]
pub fn sources_delete(
    app: AppHandle,
    request: SourceDeleteRequest,
) -> Result<CommandResponse<SourcesState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = sources::delete_source(&conn, request)?;
    Ok(CommandResponse::local_write(state))
}
