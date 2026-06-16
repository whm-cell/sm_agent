use tauri::AppHandle;

use crate::catalog::{
    self, CatalogGetRequest, CatalogGetState, CatalogSearchRequest, CatalogState,
};
use crate::error::AppError;
use crate::storage;
use crate::types::CommandResponse;

#[tauri::command]
pub fn catalog_list(app: AppHandle) -> Result<CommandResponse<CatalogState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = catalog::list_catalog(&conn)?;
    Ok(CommandResponse::read_only(state))
}

#[tauri::command]
pub fn catalog_search(
    app: AppHandle,
    request: CatalogSearchRequest,
) -> Result<CommandResponse<CatalogState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = catalog::search_catalog(&conn, request)?;
    Ok(CommandResponse::read_only(state))
}

#[tauri::command]
pub fn catalog_get(
    app: AppHandle,
    request: CatalogGetRequest,
) -> Result<CommandResponse<CatalogGetState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = catalog::get_catalog_item_state(&conn, request)?;
    Ok(CommandResponse::read_only(state))
}

#[tauri::command]
pub fn catalog_seed_samples(app: AppHandle) -> Result<CommandResponse<CatalogState>, AppError> {
    let conn = storage::open_app_database(&app)?;
    let state = catalog::seed_sample_catalog(&conn)?;
    Ok(CommandResponse::local_write(state))
}
