use std::collections::HashSet;

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::activity;
use crate::catalog::{self, CatalogItemRecord};
use crate::error::AppError;
use crate::jobs::{HealthStatus, VersionStatus};
use crate::redaction;

const MAX_NOTE_LENGTH: usize = 240;
const MAX_TAGS: usize = 8;
const MAX_TAG_LENGTH: usize = 32;
const FAVORITES_EXPORT_SCHEMA: &str = "mcpSkillsBrowserFavorites";
const FAVORITES_EXPORT_VERSION: u32 = 1;
const MAX_IMPORT_BYTES: usize = 64 * 1024;
const MAX_IMPORT_FAVORITES: usize = 128;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteHealthState {
    pub status: HealthStatus,
    pub message: String,
    pub checked_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteVersionState {
    pub status: VersionStatus,
    pub installed_version: String,
    pub latest_version: String,
    pub checked_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteRecord {
    pub item: CatalogItemRecord,
    pub note: String,
    pub tags: Vec<String>,
    pub latest_health: Option<FavoriteHealthState>,
    pub latest_version: Option<FavoriteVersionState>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoritesSummary {
    pub total: usize,
    pub tagged: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoritesState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub favorites: Vec<FavoriteRecord>,
    pub summary: FavoritesSummary,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteUpsertRequest {
    pub item_id: String,
    pub note: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteDeleteRequest {
    pub item_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoritesExportSummary {
    pub exported: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoritesExportState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub payload: String,
    pub summary: FavoritesExportSummary,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoritesImportRequest {
    pub payload: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoritesImportSummary {
    pub created: usize,
    pub updated: usize,
    pub skipped_missing_catalog: usize,
    pub skipped_duplicate: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoritesImportState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub summary: FavoritesImportSummary,
    pub favorites: FavoritesState,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct FavoritesJsonDocument {
    schema: String,
    version: u32,
    exported_at: Option<String>,
    favorites: Vec<FavoritesJsonEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct FavoritesJsonEntry {
    item_id: String,
    note: Option<String>,
    tags: Option<Vec<String>>,
}

struct RawFavoriteRow {
    item_id: String,
    note: String,
    tags_json: String,
    created_at: String,
    updated_at: String,
}

pub fn list_favorites(conn: &Connection) -> Result<FavoritesState, AppError> {
    let mut stmt = conn
        .prepare(
            r#"
            SELECT item_id, note, tags_json, created_at, updated_at
            FROM favorites
            ORDER BY updated_at DESC
            "#,
        )
        .map_err(|_| AppError::storage("Favorites could not be loaded."))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(RawFavoriteRow {
                item_id: row.get(0)?,
                note: row.get(1)?,
                tags_json: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
            })
        })
        .map_err(|_| AppError::storage("Favorites could not be loaded."))?;

    let mut favorites = Vec::new();
    for row in rows {
        favorites.push(favorite_from_raw(
            conn,
            row.map_err(|_| AppError::storage("A favorite row could not be read."))?,
        )?);
    }

    Ok(to_state(favorites))
}

pub fn upsert_favorite(
    conn: &Connection,
    request: FavoriteUpsertRequest,
) -> Result<FavoritesState, AppError> {
    let item = catalog::get_catalog_item(conn, &request.item_id)?;
    let note = validate_note(request.note.as_deref().unwrap_or_default())?;
    let tags = validate_tags(request.tags.unwrap_or_default())?;

    conn.execute(
        r#"
        INSERT INTO favorites (item_id, note, tags_json)
        VALUES (?1, ?2, ?3)
        ON CONFLICT(item_id) DO UPDATE SET
          note = excluded.note,
          tags_json = excluded.tags_json,
          updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        "#,
        params![item.id, note, json!(tags).to_string()],
    )
    .map_err(|_| AppError::storage("Favorite could not be saved."))?;

    activity::record_activity(
        conn,
        "favorite_saved",
        &format!("Favorite saved: {}", item.name),
        json!({"itemId": item.id, "tags": tags}),
    )?;
    list_favorites(conn)
}

pub fn delete_favorite(
    conn: &Connection,
    request: FavoriteDeleteRequest,
) -> Result<FavoritesState, AppError> {
    let item = catalog::get_catalog_item(conn, &request.item_id)?;
    let changed = conn
        .execute(
            "DELETE FROM favorites WHERE item_id = ?1",
            params![request.item_id],
        )
        .map_err(|_| AppError::storage("Favorite could not be removed."))?;

    if changed == 0 {
        return Err(AppError::validation("Favorite was not found."));
    }

    activity::record_activity(
        conn,
        "favorite_removed",
        &format!("Favorite removed: {}", item.name),
        json!({"itemId": item.id}),
    )?;
    list_favorites(conn)
}

pub fn export_favorites_json(conn: &Connection) -> Result<FavoritesExportState, AppError> {
    let state = list_favorites(conn)?;
    let document = FavoritesJsonDocument {
        schema: FAVORITES_EXPORT_SCHEMA.to_string(),
        version: FAVORITES_EXPORT_VERSION,
        exported_at: Some(now_iso(conn)?),
        favorites: state
            .favorites
            .iter()
            .map(|favorite| FavoritesJsonEntry {
                item_id: favorite.item.id.clone(),
                note: Some(favorite.note.clone()),
                tags: Some(favorite.tags.clone()),
            })
            .collect(),
    };
    let payload = serde_json::to_string_pretty(&document)
        .map_err(|_| AppError::storage("Favorites export could not be encoded."))?;

    Ok(FavoritesExportState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        summary: FavoritesExportSummary {
            exported: state.favorites.len(),
        },
        payload,
    })
}

pub fn import_favorites_json(
    conn: &Connection,
    request: FavoritesImportRequest,
) -> Result<FavoritesImportState, AppError> {
    if request.payload.len() > MAX_IMPORT_BYTES {
        return Err(AppError::validation(
            "Favorites import payload is too large.",
        ));
    }

    let document: FavoritesJsonDocument = serde_json::from_str(&request.payload)
        .map_err(|_| AppError::validation("Favorites import payload is not valid JSON."))?;
    validate_import_document(&document)?;

    let mut seen = HashSet::new();
    let mut summary = FavoritesImportSummary {
        created: 0,
        updated: 0,
        skipped_missing_catalog: 0,
        skipped_duplicate: 0,
    };

    for entry in document.favorites {
        let item_id = entry.item_id.trim().to_string();
        if !seen.insert(item_id.clone()) {
            summary.skipped_duplicate += 1;
            continue;
        }

        if catalog::get_catalog_item(conn, &item_id).is_err() {
            summary.skipped_missing_catalog += 1;
            continue;
        }

        let existed = favorite_exists(conn, &item_id)?;
        let note = validate_note(entry.note.as_deref().unwrap_or_default())?;
        let tags = validate_tags(entry.tags.unwrap_or_default())?;

        upsert_favorite(
            conn,
            FavoriteUpsertRequest {
                item_id,
                note: Some(note),
                tags: Some(tags),
            },
        )?;

        if existed {
            summary.updated += 1;
        } else {
            summary.created += 1;
        }
    }

    activity::record_activity(
        conn,
        "favorites_imported",
        "Favorites imported from JSON payload.",
        json!({
            "created": summary.created,
            "updated": summary.updated,
            "skippedMissingCatalog": summary.skipped_missing_catalog,
            "skippedDuplicate": summary.skipped_duplicate
        }),
    )?;

    Ok(FavoritesImportState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        summary,
        favorites: list_favorites(conn)?,
    })
}

fn favorite_from_raw(conn: &Connection, raw: RawFavoriteRow) -> Result<FavoriteRecord, AppError> {
    Ok(FavoriteRecord {
        item: catalog::get_catalog_item(conn, &raw.item_id)?,
        note: redaction::redact_for_display(&raw.note),
        tags: tags_from_json(&raw.tags_json)?,
        latest_health: latest_health_for_item(conn, &raw.item_id)?,
        latest_version: latest_version_for_item(conn, &raw.item_id)?,
        created_at: raw.created_at,
        updated_at: raw.updated_at,
    })
}

fn latest_health_for_item(
    conn: &Connection,
    item_id: &str,
) -> Result<Option<FavoriteHealthState>, AppError> {
    let row = conn
        .query_row(
            r#"
            SELECT status, safe_message, checked_at
            FROM health_checks
            WHERE item_id = ?1
            ORDER BY checked_at DESC, created_at DESC
            LIMIT 1
            "#,
            params![item_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .optional()
        .map_err(|_| AppError::storage("Favorite health status could not be loaded."))?;

    row.map(|(status, message, checked_at)| {
        Ok(FavoriteHealthState {
            status: HealthStatus::from_db(&status)?,
            message: redaction::redact_for_display(&message),
            checked_at,
        })
    })
    .transpose()
}

fn latest_version_for_item(
    conn: &Connection,
    item_id: &str,
) -> Result<Option<FavoriteVersionState>, AppError> {
    let row = conn
        .query_row(
            r#"
            SELECT status, installed_version, latest_version, checked_at
            FROM version_checks
            WHERE item_id = ?1
            ORDER BY checked_at DESC, created_at DESC
            LIMIT 1
            "#,
            params![item_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            },
        )
        .optional()
        .map_err(|_| AppError::storage("Favorite version status could not be loaded."))?;

    row.map(|(status, installed_version, latest_version, checked_at)| {
        Ok(FavoriteVersionState {
            status: VersionStatus::from_db(&status)?,
            installed_version: redaction::redact_for_display(&installed_version),
            latest_version: redaction::redact_for_display(&latest_version),
            checked_at,
        })
    })
    .transpose()
}

fn tags_from_json(tags_json: &str) -> Result<Vec<String>, AppError> {
    let tags = serde_json::from_str::<Value>(tags_json)
        .ok()
        .and_then(|value| value.as_array().cloned())
        .unwrap_or_default();

    tags.into_iter()
        .map(|value| {
            value
                .as_str()
                .map(redaction::redact_for_display)
                .ok_or_else(|| AppError::storage("Favorite tags are corrupt."))
        })
        .collect()
}

fn validate_import_document(document: &FavoritesJsonDocument) -> Result<(), AppError> {
    if document.schema != FAVORITES_EXPORT_SCHEMA || document.version != FAVORITES_EXPORT_VERSION {
        return Err(AppError::validation(
            "Favorites import payload uses an unsupported schema.",
        ));
    }
    if document.favorites.len() > MAX_IMPORT_FAVORITES {
        return Err(AppError::validation(
            "Favorites import payload has too many favorites.",
        ));
    }
    Ok(())
}

fn favorite_exists(conn: &Connection, item_id: &str) -> Result<bool, AppError> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM favorites WHERE item_id = ?1",
            params![item_id],
            |row| row.get(0),
        )
        .map_err(|_| AppError::storage("Favorite could not be checked."))?;
    Ok(count > 0)
}

fn now_iso(conn: &Connection) -> Result<String, AppError> {
    conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |row| {
        row.get(0)
    })
    .map_err(|_| AppError::storage("Current timestamp could not be generated."))
}

fn validate_note(note: &str) -> Result<String, AppError> {
    let note = note.trim();
    if note.len() > MAX_NOTE_LENGTH || note.contains('\0') {
        return Err(AppError::validation("Favorite note is invalid."));
    }
    if redaction::contains_sensitive_marker(note) {
        return Err(AppError::validation(
            "Favorite note must not include tokens or secret values.",
        ));
    }
    Ok(note.to_string())
}

fn validate_tags(tags: Vec<String>) -> Result<Vec<String>, AppError> {
    if tags.len() > MAX_TAGS {
        return Err(AppError::validation("A favorite can have at most 8 tags."));
    }

    tags.into_iter().map(|tag| validate_tag(&tag)).collect()
}

fn validate_tag(tag: &str) -> Result<String, AppError> {
    let tag = tag.trim();
    if tag.is_empty() || tag.len() > MAX_TAG_LENGTH || tag.contains('\0') {
        return Err(AppError::validation("Favorite tag is invalid."));
    }
    if redaction::contains_sensitive_marker(tag) {
        return Err(AppError::validation(
            "Favorite tags must not include tokens or secret values.",
        ));
    }
    Ok(tag.to_string())
}

fn to_state(favorites: Vec<FavoriteRecord>) -> FavoritesState {
    let tagged = favorites
        .iter()
        .filter(|favorite| !favorite.tags.is_empty())
        .count();

    FavoritesState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        summary: FavoritesSummary {
            total: favorites.len(),
            tagged,
        },
        favorites,
    }
}

fn requirement_ids() -> Vec<String> {
    vec![
        "REQ-002".to_string(),
        "REQ-004".to_string(),
        "REQ-005".to_string(),
    ]
}

fn workstream_ids() -> Vec<String> {
    vec![
        "WS-02".to_string(),
        "WS-04".to_string(),
        "WS-05".to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalog, jobs, storage};

    #[test]
    fn favorite_can_be_saved_updated_deleted() {
        let path = storage::test_database_path("favorites-crud");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");
        let item_id = catalog_state.items[0].id.clone();

        let saved = upsert_favorite(
            &conn,
            FavoriteUpsertRequest {
                item_id: item_id.clone(),
                note: Some("Useful local sample".to_string()),
                tags: Some(vec!["sample".to_string()]),
            },
        )
        .expect("favorite should save");
        assert_eq!(saved.summary.total, 1);
        assert_eq!(saved.summary.tagged, 1);

        let updated = upsert_favorite(
            &conn,
            FavoriteUpsertRequest {
                item_id: item_id.clone(),
                note: Some("Updated note".to_string()),
                tags: Some(vec!["sample".to_string(), "review".to_string()]),
            },
        )
        .expect("favorite should update");
        assert_eq!(updated.favorites[0].note, "Updated note");
        assert_eq!(updated.favorites[0].tags.len(), 2);

        let deleted = delete_favorite(&conn, FavoriteDeleteRequest { item_id })
            .expect("favorite should delete");
        assert_eq!(deleted.summary.total, 0);
    }

    #[test]
    fn favorite_requires_existing_catalog_item() {
        let path = storage::test_database_path("favorites-missing-item");
        let conn = storage::open_database(&path).expect("test database should open");

        let err = upsert_favorite(
            &conn,
            FavoriteUpsertRequest {
                item_id: "missing".to_string(),
                note: None,
                tags: None,
            },
        )
        .expect_err("missing catalog item should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
    }

    #[test]
    fn favorite_note_and_tags_survive_database_reopen() {
        let path = storage::test_database_path("favorites-reopen");
        let item_id = {
            let conn = storage::open_database(&path).expect("test database should open");
            let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");
            let item_id = catalog_state.items[0].id.clone();

            upsert_favorite(
                &conn,
                FavoriteUpsertRequest {
                    item_id: item_id.clone(),
                    note: Some("Review during weekly source audit".to_string()),
                    tags: Some(vec!["audit".to_string(), "local-first".to_string()]),
                },
            )
            .expect("favorite should save");

            item_id
        };

        let conn = storage::open_database(&path).expect("test database should reopen");
        let state = list_favorites(&conn).expect("favorites should load after reopen");
        let favorite = state
            .favorites
            .iter()
            .find(|favorite| favorite.item.id == item_id)
            .expect("favorite should persist");

        assert_eq!(favorite.note, "Review during weekly source audit");
        assert_eq!(favorite.tags, vec!["audit", "local-first"]);
    }

    #[test]
    fn favorites_include_latest_health_and_version_status() {
        let path = storage::test_database_path("favorites-health-version-status");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");
        let item_id = catalog_state.items[0].id.clone();

        upsert_favorite(
            &conn,
            FavoriteUpsertRequest {
                item_id: item_id.clone(),
                note: Some("Watch health".to_string()),
                tags: Some(vec!["ops".to_string()]),
            },
        )
        .expect("favorite should save");
        jobs::run_health_check(
            &conn,
            jobs::JobItemRequest {
                item_id: item_id.clone(),
            },
        )
        .expect("health check should run");
        jobs::run_version_check(
            &conn,
            jobs::JobItemRequest {
                item_id: item_id.clone(),
            },
        )
        .expect("version check should run");

        let state = list_favorites(&conn).expect("favorites should load");
        let favorite = state
            .favorites
            .iter()
            .find(|favorite| favorite.item.id == item_id)
            .expect("favorite should exist");

        assert_eq!(state.requirement_ids, vec!["REQ-002", "REQ-004", "REQ-005"]);
        assert_eq!(state.workstream_ids, vec!["WS-02", "WS-04", "WS-05"]);
        assert_eq!(
            favorite.latest_health.as_ref().map(|state| &state.status),
            Some(&HealthStatus::Ok)
        );
        assert_eq!(
            favorite.latest_version.as_ref().map(|state| &state.status),
            Some(&VersionStatus::Unknown)
        );
    }

    #[test]
    fn favorites_can_be_exported_and_imported_as_json_payload() {
        let path = storage::test_database_path("favorites-export-import");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");
        let item_id = catalog_state.items[0].id.clone();

        upsert_favorite(
            &conn,
            FavoriteUpsertRequest {
                item_id: item_id.clone(),
                note: Some("Exported note".to_string()),
                tags: Some(vec!["portable".to_string()]),
            },
        )
        .expect("favorite should save before export");

        let exported = export_favorites_json(&conn).expect("favorites should export");
        assert_eq!(exported.summary.exported, 1);
        assert!(exported.payload.contains(FAVORITES_EXPORT_SCHEMA));

        delete_favorite(
            &conn,
            FavoriteDeleteRequest {
                item_id: item_id.clone(),
            },
        )
        .expect("favorite should delete before import");

        let imported = import_favorites_json(
            &conn,
            FavoritesImportRequest {
                payload: exported.payload,
            },
        )
        .expect("favorites should import");

        assert_eq!(imported.summary.created, 1);
        assert_eq!(imported.summary.updated, 0);
        assert_eq!(imported.favorites.summary.total, 1);
        assert_eq!(imported.favorites.favorites[0].note, "Exported note");
        assert_eq!(imported.favorites.favorites[0].tags, vec!["portable"]);
    }

    #[test]
    fn favorites_import_updates_existing_and_skips_duplicate_or_missing_items() {
        let path = storage::test_database_path("favorites-import-policy");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");
        let item_id = catalog_state.items[0].id.clone();

        upsert_favorite(
            &conn,
            FavoriteUpsertRequest {
                item_id: item_id.clone(),
                note: Some("Old note".to_string()),
                tags: Some(vec!["old".to_string()]),
            },
        )
        .expect("favorite should save before import");

        let payload = json!({
            "schema": FAVORITES_EXPORT_SCHEMA,
            "version": FAVORITES_EXPORT_VERSION,
            "exportedAt": "2026-06-16T00:00:00.000Z",
            "favorites": [
                {
                    "itemId": item_id.clone(),
                    "note": "Imported note",
                    "tags": ["new", "edited"]
                },
                {
                    "itemId": catalog_state.items[0].id.clone(),
                    "note": "Duplicate should be skipped",
                    "tags": ["duplicate"]
                },
                {
                    "itemId": "missing-catalog-item",
                    "note": "Missing should be skipped",
                    "tags": ["missing"]
                }
            ]
        })
        .to_string();

        let imported = import_favorites_json(&conn, FavoritesImportRequest { payload })
            .expect("favorites should import with skip summary");

        assert_eq!(imported.summary.created, 0);
        assert_eq!(imported.summary.updated, 1);
        assert_eq!(imported.summary.skipped_duplicate, 1);
        assert_eq!(imported.summary.skipped_missing_catalog, 1);
        assert_eq!(imported.favorites.favorites[0].note, "Imported note");
        assert_eq!(imported.favorites.favorites[0].tags, vec!["new", "edited"]);
    }

    #[test]
    fn favorites_import_rejects_secret_like_notes() {
        let path = storage::test_database_path("favorites-import-secret");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");
        let payload = json!({
            "schema": FAVORITES_EXPORT_SCHEMA,
            "version": FAVORITES_EXPORT_VERSION,
            "favorites": [
                {
                    "itemId": catalog_state.items[0].id,
                    "note": "api_key=abc123",
                    "tags": ["review"]
                }
            ]
        })
        .to_string();

        let err = import_favorites_json(&conn, FavoritesImportRequest { payload })
            .expect_err("secret-like notes should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
    }

    #[test]
    fn favorite_note_rejects_secret_like_values() {
        let path = storage::test_database_path("favorites-secret-note");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");

        let err = upsert_favorite(
            &conn,
            FavoriteUpsertRequest {
                item_id: catalog_state.items[0].id.clone(),
                note: Some("token=abc123".to_string()),
                tags: None,
            },
        )
        .expect_err("secret note should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
    }
}
