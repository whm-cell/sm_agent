use tauri::AppHandle;

use crate::error::AppError;
use crate::favorites::{
    self, FavoriteDeleteRequest, FavoriteUpsertRequest, FavoritesExportState,
    FavoritesImportRequest, FavoritesImportState, FavoritesState,
};
use crate::storage;
use crate::types::CommandResponse;

#[tauri::command]
pub fn favorites_list(app: AppHandle) -> Result<CommandResponse<FavoritesState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = favorites::list_favorites(&conn)?;
    Ok(CommandResponse::read_only(state))
}

#[tauri::command]
pub fn favorites_upsert(
    app: AppHandle,
    request: FavoriteUpsertRequest,
) -> Result<CommandResponse<FavoritesState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = favorites::upsert_favorite(&conn, request)?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn favorites_delete(
    app: AppHandle,
    request: FavoriteDeleteRequest,
) -> Result<CommandResponse<FavoritesState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = favorites::delete_favorite(&conn, request)?;
    Ok(CommandResponse::local_write(state))
}

#[tauri::command]
pub fn favorites_export_json(
    app: AppHandle,
) -> Result<CommandResponse<FavoritesExportState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = favorites::export_favorites_json(&conn)?;
    Ok(CommandResponse::read_only(state))
}

#[tauri::command]
pub fn favorites_import_json(
    app: AppHandle,
    request: FavoritesImportRequest,
) -> Result<CommandResponse<FavoritesImportState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = favorites::import_favorites_json(&conn, request)?;
    Ok(CommandResponse::local_write(state))
}
