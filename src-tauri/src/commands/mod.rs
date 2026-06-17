mod activity;
mod ai_explain;
mod ai_provider;
mod catalog;
mod dashboard;
mod favorites;
mod jobs;
mod settings;
mod sources;

pub use activity::{activity_get, activity_list};
pub use ai_explain::{ai_explain, ai_explain_material, ai_explanation_get};
pub use ai_provider::{ai_provider_key_set, ai_provider_key_unset, ai_provider_status};
pub use catalog::{catalog_get, catalog_list, catalog_search, catalog_seed_samples};
pub use dashboard::dashboard_summary;
pub use favorites::{
    favorites_delete, favorites_export_json, favorites_import_json, favorites_list,
    favorites_upsert,
};
pub use jobs::{
    health_check, health_check_many, jobs_cancel, jobs_history, version_check, version_check_many,
};
pub use settings::{settings_get, settings_reset, settings_update};
pub use sources::{
    sources_create, sources_delete, sources_list, sources_seed_defaults, sources_sync,
    sources_update,
};
