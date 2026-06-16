use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::activity;
use crate::error::AppError;
use crate::redaction;
use crate::sources;

const SAMPLE_MCP_ITEM_ID: &str = "sample-mcp-filesystem";
const SAMPLE_SKILL_ITEM_ID: &str = "sample-agent-skill-browser";
const DEFAULT_SEARCH_LIMIT: usize = 50;
const MAX_SEARCH_LIMIT: usize = 100;
const MAX_CATALOG_ID_LENGTH: usize = 120;
const MAX_CATALOG_NAME_LENGTH: usize = 120;
const MAX_CATALOG_SUMMARY_LENGTH: usize = 500;
const MAX_SEARCH_QUERY_LENGTH: usize = 120;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CatalogItemType {
    McpServer,
    AgentSkill,
}

impl CatalogItemType {
    fn as_str(&self) -> &'static str {
        match self {
            Self::McpServer => "mcpServer",
            Self::AgentSkill => "agentSkill",
        }
    }

    fn from_db(value: &str) -> Result<Self, AppError> {
        match value {
            "mcpServer" => Ok(Self::McpServer),
            "agentSkill" => Ok(Self::AgentSkill),
            _ => Err(AppError::storage("A catalog item has an unknown type.")),
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogMetadataSummary {
    pub keys: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItemRecord {
    pub id: String,
    pub source_id: String,
    pub source_label: String,
    pub name: String,
    pub item_type: CatalogItemType,
    pub summary: String,
    pub metadata: CatalogMetadataSummary,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogItemDraft {
    pub id: String,
    pub source_id: String,
    pub name: String,
    pub item_type: CatalogItemType,
    pub summary: String,
    pub metadata: Value,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogSummary {
    pub total: usize,
    pub mcp_servers: usize,
    pub agent_skills: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub items: Vec<CatalogItemRecord>,
    pub summary: CatalogSummary,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogGetRequest {
    pub item_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogGetState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub item: CatalogItemRecord,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogSearchRequest {
    pub query: Option<String>,
    pub item_type: Option<CatalogItemType>,
    pub source_id: Option<String>,
    pub limit: Option<usize>,
}

struct RawCatalogRow {
    id: String,
    source_id: String,
    source_label: String,
    name: String,
    item_type: String,
    summary: String,
    metadata_json: String,
    created_at: String,
    updated_at: String,
}

pub fn search_catalog(
    conn: &Connection,
    request: CatalogSearchRequest,
) -> Result<CatalogState, AppError> {
    let query = validate_search_query(request.query.as_deref().unwrap_or_default())?;
    let source_id = match request.source_id {
        Some(source_id) => Some(validate_search_source_id(&source_id)?),
        None => None,
    };
    let limit = request
        .limit
        .unwrap_or(DEFAULT_SEARCH_LIMIT)
        .min(MAX_SEARCH_LIMIT);
    let query_lower = query.to_ascii_lowercase();
    let all_items = list_catalog(conn)?.items;

    let filtered = all_items
        .into_iter()
        .filter(|item| {
            if let Some(item_type) = &request.item_type {
                if &item.item_type != item_type {
                    return false;
                }
            }

            if let Some(source_id) = &source_id {
                if &item.source_id != source_id {
                    return false;
                }
            }

            query_lower.is_empty() || item_matches_query(item, &query_lower)
        })
        .take(limit)
        .collect();

    Ok(to_state(filtered))
}

pub fn list_catalog(conn: &Connection) -> Result<CatalogState, AppError> {
    let mut stmt = conn
        .prepare(
            r#"
            SELECT
              catalog_items.id,
              catalog_items.source_id,
              sources.label,
              catalog_items.name,
              catalog_items.item_type,
              catalog_items.summary,
              catalog_items.metadata_json,
              catalog_items.created_at,
              catalog_items.updated_at
            FROM catalog_items
            JOIN sources ON sources.id = catalog_items.source_id
            ORDER BY catalog_items.name COLLATE NOCASE ASC
            "#,
        )
        .map_err(|_| AppError::storage("Catalog items could not be loaded."))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(RawCatalogRow {
                id: row.get(0)?,
                source_id: row.get(1)?,
                source_label: row.get(2)?,
                name: row.get(3)?,
                item_type: row.get(4)?,
                summary: row.get(5)?,
                metadata_json: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        })
        .map_err(|_| AppError::storage("Catalog items could not be loaded."))?;

    let mut items = Vec::new();
    for row in rows {
        items.push(catalog_from_raw(row.map_err(|_| {
            AppError::storage("A catalog item row could not be read.")
        })?)?);
    }

    Ok(to_state(items))
}

pub fn get_catalog_item_state(
    conn: &Connection,
    request: CatalogGetRequest,
) -> Result<CatalogGetState, AppError> {
    Ok(CatalogGetState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        item: get_catalog_item(conn, &request.item_id)?,
    })
}

pub fn seed_sample_catalog(conn: &Connection) -> Result<CatalogState, AppError> {
    sources::seed_default_sources(conn)?;

    upsert_sample_item(
        conn,
        SAMPLE_MCP_ITEM_ID,
        "official-mcp-registry",
        "Filesystem MCP Server",
        CatalogItemType::McpServer,
        "Sample cached MCP server metadata for favorites and dashboard smoke.",
        json!({"origin": "sample", "capability": "filesystem"}),
    )?;
    upsert_sample_item(
        conn,
        SAMPLE_SKILL_ITEM_ID,
        "local-agent-skills",
        "Browser Control Skill",
        CatalogItemType::AgentSkill,
        "Sample local Agent Skill metadata; does not execute any skill scripts.",
        json!({"origin": "sample", "capability": "browser"}),
    )?;
    activity::record_activity(
        conn,
        "catalog_seeded",
        "Sample catalog items seeded.",
        json!({"itemIds": [SAMPLE_MCP_ITEM_ID, SAMPLE_SKILL_ITEM_ID]}),
    )?;

    list_catalog(conn)
}

pub fn get_catalog_item(conn: &Connection, item_id: &str) -> Result<CatalogItemRecord, AppError> {
    validate_id(item_id)?;

    let row = conn
        .query_row(
            r#"
            SELECT
              catalog_items.id,
              catalog_items.source_id,
              sources.label,
              catalog_items.name,
              catalog_items.item_type,
              catalog_items.summary,
              catalog_items.metadata_json,
              catalog_items.created_at,
              catalog_items.updated_at
            FROM catalog_items
            JOIN sources ON sources.id = catalog_items.source_id
            WHERE catalog_items.id = ?1
            "#,
            params![item_id],
            |row| {
                Ok(RawCatalogRow {
                    id: row.get(0)?,
                    source_id: row.get(1)?,
                    source_label: row.get(2)?,
                    name: row.get(3)?,
                    item_type: row.get(4)?,
                    summary: row.get(5)?,
                    metadata_json: row.get(6)?,
                    created_at: row.get(7)?,
                    updated_at: row.get(8)?,
                })
            },
        )
        .map_err(|_| AppError::validation("Catalog item was not found."))?;

    catalog_from_raw(row)
}

fn upsert_sample_item(
    conn: &Connection,
    id: &str,
    source_id: &str,
    name: &str,
    item_type: CatalogItemType,
    summary: &str,
    metadata: Value,
) -> Result<(), AppError> {
    upsert_catalog_item(
        conn,
        CatalogItemDraft {
            id: id.to_string(),
            source_id: source_id.to_string(),
            name: name.to_string(),
            item_type,
            summary: summary.to_string(),
            metadata,
        },
    )
}

pub fn upsert_catalog_item(conn: &Connection, draft: CatalogItemDraft) -> Result<(), AppError> {
    let draft = validate_catalog_draft(draft)?;

    conn.execute(
        r#"
        INSERT INTO catalog_items (
          id,
          source_id,
          name,
          item_type,
          summary,
          metadata_json
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        ON CONFLICT(id) DO UPDATE SET
          source_id = excluded.source_id,
          name = excluded.name,
          item_type = excluded.item_type,
          summary = excluded.summary,
          metadata_json = excluded.metadata_json,
          updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        "#,
        params![
            draft.id,
            draft.source_id,
            draft.name,
            draft.item_type.as_str(),
            draft.summary,
            draft.metadata.to_string()
        ],
    )
    .map_err(|_| AppError::storage("Catalog item could not be saved."))?;

    Ok(())
}

fn catalog_from_raw(raw: RawCatalogRow) -> Result<CatalogItemRecord, AppError> {
    Ok(CatalogItemRecord {
        id: raw.id,
        source_id: raw.source_id,
        source_label: raw.source_label,
        name: raw.name,
        item_type: CatalogItemType::from_db(&raw.item_type)?,
        summary: redaction::redact_for_display(&raw.summary),
        metadata: metadata_summary(&raw.metadata_json),
        created_at: raw.created_at,
        updated_at: raw.updated_at,
    })
}

fn metadata_summary(metadata_json: &str) -> CatalogMetadataSummary {
    let keys = serde_json::from_str::<Value>(metadata_json)
        .ok()
        .and_then(|value| {
            value
                .as_object()
                .map(|object| object.keys().cloned().collect())
        })
        .unwrap_or_default();

    CatalogMetadataSummary { keys }
}

fn to_state(items: Vec<CatalogItemRecord>) -> CatalogState {
    let mcp_servers = items
        .iter()
        .filter(|item| item.item_type == CatalogItemType::McpServer)
        .count();
    let agent_skills = items
        .iter()
        .filter(|item| item.item_type == CatalogItemType::AgentSkill)
        .count();

    CatalogState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        summary: CatalogSummary {
            total: items.len(),
            mcp_servers,
            agent_skills,
        },
        items,
    }
}

fn validate_id(id: &str) -> Result<(), AppError> {
    if id.trim().is_empty()
        || id.len() > MAX_CATALOG_ID_LENGTH
        || id.contains('\0')
        || id.contains('/')
        || id.contains('\\')
    {
        return Err(AppError::validation("Catalog item id is invalid."));
    }
    Ok(())
}

fn validate_catalog_draft(draft: CatalogItemDraft) -> Result<CatalogItemDraft, AppError> {
    validate_id(&draft.id)?;
    validate_id(&draft.source_id)?;

    let name = draft.name.trim();
    if name.len() < 2 || name.len() > MAX_CATALOG_NAME_LENGTH || name.contains('\0') {
        return Err(AppError::validation("Catalog item name is invalid."));
    }
    if redaction::contains_sensitive_marker(name) {
        return Err(AppError::validation(
            "Catalog item name must not include tokens or secret values.",
        ));
    }

    let summary = draft.summary.trim();
    if summary.len() > MAX_CATALOG_SUMMARY_LENGTH || summary.contains('\0') {
        return Err(AppError::validation("Catalog item summary is invalid."));
    }

    Ok(CatalogItemDraft {
        id: draft.id.trim().to_string(),
        source_id: draft.source_id.trim().to_string(),
        name: name.to_string(),
        item_type: draft.item_type,
        summary: redaction::redact_for_display(summary),
        metadata: draft.metadata,
    })
}

fn validate_search_query(query: &str) -> Result<String, AppError> {
    let query = query.trim();
    if query.len() > MAX_SEARCH_QUERY_LENGTH || query.contains('\0') {
        return Err(AppError::validation("Catalog search query is invalid."));
    }
    Ok(query.to_string())
}

fn validate_search_source_id(source_id: &str) -> Result<String, AppError> {
    validate_id(source_id)?;
    Ok(source_id.trim().to_string())
}

fn item_matches_query(item: &CatalogItemRecord, query_lower: &str) -> bool {
    let haystack =
        format!("{} {} {}", item.name, item.summary, item.source_label).to_ascii_lowercase();
    haystack.contains(query_lower)
}

fn requirement_ids() -> Vec<String> {
    vec!["REQ-002".to_string(), "REQ-003".to_string()]
}

fn workstream_ids() -> Vec<String> {
    vec!["WS-02".to_string(), "WS-03".to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage;

    #[test]
    fn sample_catalog_can_be_seeded_and_listed() {
        let path = storage::test_database_path("catalog-seed");
        let conn = storage::open_database(&path).expect("test database should open");

        let state = seed_sample_catalog(&conn).expect("sample catalog should seed");

        assert_eq!(state.requirement_ids, vec!["REQ-002", "REQ-003"]);
        assert_eq!(state.workstream_ids, vec!["WS-02", "WS-03"]);
        assert_eq!(state.summary.total, 2);
        assert_eq!(state.summary.mcp_servers, 1);
        assert_eq!(state.summary.agent_skills, 1);
        assert!(state.items.iter().any(|item| item.id == SAMPLE_MCP_ITEM_ID));
    }

    #[test]
    fn sample_catalog_persists_across_reopen() {
        let path = storage::test_database_path("catalog-persistence");
        {
            let conn = storage::open_database(&path).expect("test database should open");
            seed_sample_catalog(&conn).expect("sample catalog should seed");
        }

        let conn = storage::open_database(&path).expect("test database should reopen");
        let state = list_catalog(&conn).expect("catalog should reload");

        assert_eq!(state.summary.total, 2);
    }

    #[test]
    fn catalog_search_filters_cached_items() {
        let path = storage::test_database_path("catalog-search");
        let conn = storage::open_database(&path).expect("test database should open");
        seed_sample_catalog(&conn).expect("sample catalog should seed");

        let state = search_catalog(
            &conn,
            CatalogSearchRequest {
                query: Some("browser".to_string()),
                item_type: Some(CatalogItemType::AgentSkill),
                source_id: None,
                limit: Some(10),
            },
        )
        .expect("catalog search should work");

        assert_eq!(state.summary.total, 1);
        assert_eq!(state.items[0].item_type, CatalogItemType::AgentSkill);
    }

    #[test]
    fn catalog_get_returns_one_cached_item() {
        let path = storage::test_database_path("catalog-get");
        let conn = storage::open_database(&path).expect("test database should open");
        seed_sample_catalog(&conn).expect("sample catalog should seed");

        let state = get_catalog_item_state(
            &conn,
            CatalogGetRequest {
                item_id: SAMPLE_MCP_ITEM_ID.to_string(),
            },
        )
        .expect("catalog item should load");

        assert_eq!(state.item.id, SAMPLE_MCP_ITEM_ID);
        assert_eq!(state.requirement_ids, vec!["REQ-002", "REQ-003"]);
    }
}
