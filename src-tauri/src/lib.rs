mod activity;
mod adapters;
mod ai_explain;
mod ai_provider;
mod catalog;
mod commands;
mod dashboard;
mod error;
mod favorites;
mod jobs;
mod network;
mod redaction;
mod settings;
mod source_parsers;
mod sources;
mod storage;
mod types;

pub use commands::{
    activity_get, activity_list, ai_explain, ai_explain_material, ai_explanation_get,
    ai_provider_key_set, ai_provider_key_unset, ai_provider_status, catalog_get, catalog_list,
    catalog_search, catalog_seed_samples, dashboard_summary, favorites_delete,
    favorites_export_json, favorites_import_json, favorites_list, favorites_upsert, health_check,
    health_check_many, jobs_cancel, jobs_history, settings_get, settings_reset, settings_update,
    sources_create, sources_delete, sources_list, sources_seed_defaults, sources_sync,
    sources_update, version_check, version_check_many,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            dashboard_summary,
            ai_explain,
            ai_explain_material,
            ai_explanation_get,
            ai_provider_status,
            ai_provider_key_set,
            ai_provider_key_unset,
            activity_list,
            activity_get,
            catalog_list,
            catalog_search,
            catalog_get,
            catalog_seed_samples,
            favorites_list,
            favorites_upsert,
            favorites_delete,
            favorites_export_json,
            favorites_import_json,
            health_check,
            health_check_many,
            version_check,
            version_check_many,
            jobs_cancel,
            jobs_history,
            settings_get,
            settings_update,
            settings_reset,
            sources_list,
            sources_seed_defaults,
            sources_create,
            sources_update,
            sources_sync,
            sources_delete
        ])
        .run(tauri::generate_context!())
        .expect("error while running MCP Skills Browser");
}
