use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::activity;
use crate::catalog::{self, CatalogItemRecord};
use crate::error::AppError;
use crate::redaction;

const MAX_NOTE_LENGTH: usize = 240;
const MAX_TAGS: usize = 8;
const MAX_TAG_LENGTH: usize = 32;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteRecord {
    pub item: CatalogItemRecord,
    pub note: String,
    pub tags: Vec<String>,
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

fn favorite_from_raw(conn: &Connection, raw: RawFavoriteRow) -> Result<FavoriteRecord, AppError> {
    Ok(FavoriteRecord {
        item: catalog::get_catalog_item(conn, &raw.item_id)?,
        note: redaction::redact_for_display(&raw.note),
        tags: tags_from_json(&raw.tags_json)?,
        created_at: raw.created_at,
        updated_at: raw.updated_at,
    })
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
    vec!["REQ-002".to_string()]
}

fn workstream_ids() -> Vec<String> {
    vec!["WS-02".to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalog, storage};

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
