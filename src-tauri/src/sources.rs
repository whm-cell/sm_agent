use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::error::AppError;
use crate::redaction;

const MAX_LABEL_LENGTH: usize = 80;
const MAX_LOCATION_LENGTH: usize = 400;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SourceKind {
    OfficialRegistry,
    GitHubRepository,
    LocalSkillDirectory,
    CustomJsonCatalog,
    OpenSkillsCatalog,
}

impl SourceKind {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Self::OfficialRegistry => "officialRegistry",
            Self::GitHubRepository => "gitHubRepository",
            Self::LocalSkillDirectory => "localSkillDirectory",
            Self::CustomJsonCatalog => "customJsonCatalog",
            Self::OpenSkillsCatalog => "openSkillsCatalog",
        }
    }

    pub(crate) fn from_db(value: &str) -> Result<Self, AppError> {
        match value {
            "officialRegistry" => Ok(Self::OfficialRegistry),
            "gitHubRepository" => Ok(Self::GitHubRepository),
            "localSkillDirectory" => Ok(Self::LocalSkillDirectory),
            "customJsonCatalog" => Ok(Self::CustomJsonCatalog),
            "openSkillsCatalog" => Ok(Self::OpenSkillsCatalog),
            _ => Err(AppError::storage("A local source has an unknown type.")),
        }
    }

    fn allows_network(&self) -> bool {
        !matches!(self, Self::LocalSkillDirectory)
    }

    fn requires_location(&self) -> bool {
        matches!(
            self,
            Self::CustomJsonCatalog | Self::LocalSkillDirectory | Self::OpenSkillsCatalog
        )
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SourceConfigStatus {
    Configured,
    Missing,
    Corrupt,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceConfigSummary {
    pub status: SourceConfigStatus,
    pub location_display: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceRecord {
    pub id: String,
    pub label: String,
    pub kind: SourceKind,
    pub enabled: bool,
    pub network_allowed: bool,
    pub configuration: SourceConfigSummary,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceSummary {
    pub total: usize,
    pub enabled: usize,
    pub network_allowed: usize,
    pub local_only: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourcesState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub sources: Vec<SourceRecord>,
    pub summary: SourceSummary,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceCreateRequest {
    pub label: String,
    pub kind: SourceKind,
    pub enabled: bool,
    pub network_allowed: bool,
    pub location: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceUpdateRequest {
    pub id: String,
    pub label: Option<String>,
    pub enabled: Option<bool>,
    pub network_allowed: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceDeleteRequest {
    pub id: String,
}

struct DefaultSource {
    id: &'static str,
    label: &'static str,
    kind: SourceKind,
    enabled: bool,
    network_allowed: bool,
    location: &'static str,
}

struct RawSourceRow {
    id: String,
    label: String,
    kind: String,
    enabled: i64,
    network_allowed: i64,
    config_json: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSyncConfig {
    pub id: String,
    pub label: String,
    pub kind: SourceKind,
    pub enabled: bool,
    pub network_allowed: bool,
    pub location: Option<String>,
}

pub fn list_sources(conn: &Connection) -> Result<SourcesState, AppError> {
    let mut stmt = conn
        .prepare(
            r#"
            SELECT
              id,
              label,
              kind,
              enabled,
              network_allowed,
              config_json,
              created_at,
              updated_at
            FROM sources
            ORDER BY label COLLATE NOCASE ASC
            "#,
        )
        .map_err(|_| AppError::storage("Local sources could not be loaded."))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(RawSourceRow {
                id: row.get(0)?,
                label: row.get(1)?,
                kind: row.get(2)?,
                enabled: row.get(3)?,
                network_allowed: row.get(4)?,
                config_json: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })
        .map_err(|_| AppError::storage("Local sources could not be loaded."))?;

    let mut sources = Vec::new();
    for row in rows {
        sources.push(source_from_raw(row.map_err(|_| {
            AppError::storage("A local source row could not be read.")
        })?)?);
    }

    Ok(to_state(sources))
}

pub fn source_sync_config(
    conn: &Connection,
    source_id: &str,
) -> Result<SourceSyncConfig, AppError> {
    let raw = raw_source_by_id(conn, source_id)?;
    Ok(SourceSyncConfig {
        id: raw.id,
        label: raw.label,
        kind: SourceKind::from_db(&raw.kind)?,
        enabled: i64_to_bool(raw.enabled)?,
        network_allowed: i64_to_bool(raw.network_allowed)?,
        location: config_location(&raw.config_json)?,
    })
}

pub fn seed_default_sources(conn: &Connection) -> Result<SourcesState, AppError> {
    for source in default_sources() {
        conn.execute(
            r#"
            INSERT OR IGNORE INTO sources (
              id,
              label,
              kind,
              enabled,
              network_allowed,
              config_json
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            "#,
            params![
                source.id,
                source.label,
                source.kind.as_str(),
                bool_to_i64(source.enabled),
                bool_to_i64(source.network_allowed),
                config_json(Some(source.location))
            ],
        )
        .map_err(|_| AppError::storage("Default sources could not be initialized."))?;
    }

    list_sources(conn)
}

pub fn create_source(
    conn: &Connection,
    request: SourceCreateRequest,
) -> Result<SourcesState, AppError> {
    let label = validate_label(&request.label)?;
    let location = validate_location(request.kind.clone(), request.location.as_deref())?;
    validate_network_policy(&request.kind, request.network_allowed)?;
    let id = generated_source_id(&label);

    conn.execute(
        r#"
        INSERT INTO sources (
          id,
          label,
          kind,
          enabled,
          network_allowed,
          config_json
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        "#,
        params![
            id,
            label,
            request.kind.as_str(),
            bool_to_i64(request.enabled),
            bool_to_i64(request.network_allowed),
            config_json(location.as_deref())
        ],
    )
    .map_err(|_| AppError::storage("Local source could not be created."))?;

    list_sources(conn)
}

pub fn update_source(
    conn: &Connection,
    request: SourceUpdateRequest,
) -> Result<SourcesState, AppError> {
    let current = raw_source_by_id(conn, &request.id)?;
    let kind = SourceKind::from_db(&current.kind)?;
    let label = match request.label {
        Some(label) => validate_label(&label)?,
        None => current.label,
    };
    let enabled = request.enabled.unwrap_or(i64_to_bool(current.enabled)?);
    let network_allowed = request
        .network_allowed
        .unwrap_or(i64_to_bool(current.network_allowed)?);

    validate_network_policy(&kind, network_allowed)?;

    conn.execute(
        r#"
        UPDATE sources
        SET
          label = ?1,
          enabled = ?2,
          network_allowed = ?3,
          updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        WHERE id = ?4
        "#,
        params![
            label,
            bool_to_i64(enabled),
            bool_to_i64(network_allowed),
            request.id
        ],
    )
    .map_err(|_| AppError::storage("Local source could not be updated."))?;

    list_sources(conn)
}

pub fn delete_source(
    conn: &Connection,
    request: SourceDeleteRequest,
) -> Result<SourcesState, AppError> {
    validate_id(&request.id)?;

    let changed = conn
        .execute("DELETE FROM sources WHERE id = ?1", params![request.id])
        .map_err(|_| AppError::storage("Local source could not be deleted."))?;

    if changed == 0 {
        return Err(AppError::validation("Source was not found."));
    }

    list_sources(conn)
}

fn raw_source_by_id(conn: &Connection, id: &str) -> Result<RawSourceRow, AppError> {
    validate_id(id)?;

    conn.query_row(
        r#"
        SELECT
          id,
          label,
          kind,
          enabled,
          network_allowed,
          config_json,
          created_at,
          updated_at
        FROM sources
        WHERE id = ?1
        "#,
        params![id],
        |row| {
            Ok(RawSourceRow {
                id: row.get(0)?,
                label: row.get(1)?,
                kind: row.get(2)?,
                enabled: row.get(3)?,
                network_allowed: row.get(4)?,
                config_json: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        },
    )
    .map_err(|_| AppError::validation("Source was not found."))
}

fn source_from_raw(raw: RawSourceRow) -> Result<SourceRecord, AppError> {
    Ok(SourceRecord {
        id: raw.id,
        label: raw.label,
        kind: SourceKind::from_db(&raw.kind)?,
        enabled: i64_to_bool(raw.enabled)?,
        network_allowed: i64_to_bool(raw.network_allowed)?,
        configuration: config_summary(&raw.config_json),
        created_at: raw.created_at,
        updated_at: raw.updated_at,
    })
}

fn config_summary(config_json: &str) -> SourceConfigSummary {
    match config_location(config_json) {
        Ok(Some(value)) => SourceConfigSummary {
            status: SourceConfigStatus::Configured,
            location_display: Some(redaction::redact_for_display(&value)),
        },
        Ok(None) => SourceConfigSummary {
            status: SourceConfigStatus::Missing,
            location_display: None,
        },
        Err(_) => SourceConfigSummary {
            status: SourceConfigStatus::Corrupt,
            location_display: None,
        },
    }
}

fn config_location(config_json: &str) -> Result<Option<String>, AppError> {
    let parsed = serde_json::from_str::<Value>(config_json)
        .map_err(|_| AppError::storage("Source configuration is corrupt."))?;
    let location = parsed
        .get("location")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());

    Ok(location.map(ToString::to_string))
}

fn config_json(location: Option<&str>) -> String {
    let location = location.unwrap_or_default();
    json!({
        "configVersion": 1,
        "location": location
    })
    .to_string()
}

fn to_state(sources: Vec<SourceRecord>) -> SourcesState {
    let enabled = sources.iter().filter(|source| source.enabled).count();
    let network_allowed = sources
        .iter()
        .filter(|source| source.network_allowed)
        .count();
    let local_only = sources
        .iter()
        .filter(|source| matches!(source.kind, SourceKind::LocalSkillDirectory))
        .count();

    SourcesState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        summary: SourceSummary {
            total: sources.len(),
            enabled,
            network_allowed,
            local_only,
        },
        sources,
    }
}

fn validate_label(label: &str) -> Result<String, AppError> {
    let label = label.trim();
    if label.len() < 2 || label.len() > MAX_LABEL_LENGTH {
        return Err(AppError::validation(
            "Source label must be between 2 and 80 characters.",
        ));
    }

    if label.contains('\0') {
        return Err(AppError::validation(
            "Source label contains an invalid character.",
        ));
    }

    Ok(label.to_string())
}

fn validate_id(id: &str) -> Result<(), AppError> {
    if id.trim().is_empty() || id.contains('\0') {
        return Err(AppError::validation("Source id is invalid."));
    }

    Ok(())
}

fn validate_network_policy(kind: &SourceKind, network_allowed: bool) -> Result<(), AppError> {
    if network_allowed && !kind.allows_network() {
        return Err(AppError::validation(
            "Local skill directory sources cannot enable network access.",
        ));
    }

    Ok(())
}

fn validate_location(kind: SourceKind, location: Option<&str>) -> Result<Option<String>, AppError> {
    let trimmed = location.map(str::trim).filter(|value| !value.is_empty());

    if kind.requires_location() && trimmed.is_none() {
        return Err(AppError::validation("Source location is required."));
    }

    let Some(value) = trimmed else {
        return Ok(None);
    };

    if value.len() > MAX_LOCATION_LENGTH || value.contains('\0') {
        return Err(AppError::validation("Source location is invalid."));
    }

    if redaction::contains_sensitive_marker(value) {
        return Err(AppError::validation(
            "Source location must not include tokens or secret values.",
        ));
    }

    match kind {
        SourceKind::OfficialRegistry
        | SourceKind::GitHubRepository
        | SourceKind::OpenSkillsCatalog => {
            if !value.starts_with("https://") {
                return Err(AppError::validation(
                    "Network source locations must use https URLs.",
                ));
            }
        }
        SourceKind::CustomJsonCatalog => {
            if value.contains("://") && !value.starts_with("https://") {
                return Err(AppError::validation(
                    "Network source locations must use https URLs.",
                ));
            }
        }
        SourceKind::LocalSkillDirectory => {
            if value.contains("://") {
                return Err(AppError::validation(
                    "Local skill directory sources must use a local path label.",
                ));
            }
        }
    }

    Ok(Some(value.to_string()))
}

fn generated_source_id(label: &str) -> String {
    let slug = label
        .to_ascii_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);

    format!("custom-{}-{}", slug, millis)
}

fn bool_to_i64(value: bool) -> i64 {
    if value {
        1
    } else {
        0
    }
}

fn i64_to_bool(value: i64) -> Result<bool, AppError> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(AppError::storage(
            "A local source has corrupt boolean state.",
        )),
    }
}

fn default_sources() -> Vec<DefaultSource> {
    vec![
        DefaultSource {
            id: "official-mcp-registry",
            label: "Official MCP Registry",
            kind: SourceKind::OfficialRegistry,
            enabled: false,
            network_allowed: false,
            location: "https://registry.modelcontextprotocol.io",
        },
        DefaultSource {
            id: "local-agent-skills",
            label: "Local Agent Skills",
            kind: SourceKind::LocalSkillDirectory,
            enabled: true,
            network_allowed: false,
            location: "local skill roots",
        },
    ]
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
    use crate::storage;

    #[test]
    fn default_sources_can_be_seeded_and_listed() {
        let path = storage::test_database_path("sources-defaults");
        let conn = storage::open_database(&path).expect("test database should open");

        let state = seed_default_sources(&conn).expect("default sources should seed");

        assert_eq!(state.requirement_ids, vec!["REQ-002"]);
        assert_eq!(state.workstream_ids, vec!["WS-02"]);
        assert_eq!(state.summary.total, 2);
        assert_eq!(state.summary.enabled, 1);
        assert_eq!(state.summary.network_allowed, 0);
    }

    #[test]
    fn custom_source_persists_across_reopen() {
        let path = storage::test_database_path("sources-persistence");
        {
            let conn = storage::open_database(&path).expect("test database should open");
            create_source(
                &conn,
                SourceCreateRequest {
                    label: "Team Catalog".to_string(),
                    kind: SourceKind::CustomJsonCatalog,
                    enabled: true,
                    network_allowed: true,
                    location: Some("https://example.test/catalog.json".to_string()),
                },
            )
            .expect("source should create");
        }

        let conn = storage::open_database(&path).expect("test database should reopen");
        let state = list_sources(&conn).expect("sources should reload");

        assert_eq!(state.summary.total, 1);
        assert_eq!(state.sources[0].label, "Team Catalog");
        assert_eq!(state.sources[0].kind, SourceKind::CustomJsonCatalog);
        assert!(state.sources[0].enabled);
        assert!(state.sources[0].network_allowed);
    }

    #[test]
    fn local_sources_reject_network_access() {
        let path = storage::test_database_path("sources-local-network");
        let conn = storage::open_database(&path).expect("test database should open");
        let err = create_source(
            &conn,
            SourceCreateRequest {
                label: "Local Skills".to_string(),
                kind: SourceKind::LocalSkillDirectory,
                enabled: true,
                network_allowed: true,
                location: Some("local skill roots".to_string()),
            },
        )
        .expect_err("local source network should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
    }

    #[test]
    fn source_location_rejects_embedded_secrets() {
        let path = storage::test_database_path("sources-secret-location");
        let conn = storage::open_database(&path).expect("test database should open");
        let err = create_source(
            &conn,
            SourceCreateRequest {
                label: "Secret Catalog".to_string(),
                kind: SourceKind::CustomJsonCatalog,
                enabled: true,
                network_allowed: true,
                location: Some("https://example.test/catalog.json?token=abc123".to_string()),
            },
        )
        .expect_err("tokenized source URL should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
    }

    #[test]
    fn open_skills_source_requires_https_location() {
        let path = storage::test_database_path("sources-open-skills-https");
        let conn = storage::open_database(&path).expect("test database should open");
        let err = create_source(
            &conn,
            SourceCreateRequest {
                label: "Open Skills".to_string(),
                kind: SourceKind::OpenSkillsCatalog,
                enabled: true,
                network_allowed: true,
                location: Some("http://skills.example.test/catalog.json".to_string()),
            },
        )
        .expect_err("open skills source should require https");

        assert_eq!(err.code, "VALIDATION_ERROR");
        assert!(err.message.contains("https"));
    }

    #[test]
    fn source_update_and_delete_are_local_writes() {
        let path = storage::test_database_path("sources-update-delete");
        let conn = storage::open_database(&path).expect("test database should open");
        let created = create_source(
            &conn,
            SourceCreateRequest {
                label: "Team Catalog".to_string(),
                kind: SourceKind::CustomJsonCatalog,
                enabled: true,
                network_allowed: true,
                location: Some("https://example.test/catalog.json".to_string()),
            },
        )
        .expect("source should create");
        let id = created.sources[0].id.clone();

        let updated = update_source(
            &conn,
            SourceUpdateRequest {
                id: id.clone(),
                label: Some("Team Catalog Disabled".to_string()),
                enabled: Some(false),
                network_allowed: Some(false),
            },
        )
        .expect("source should update");

        assert_eq!(updated.sources[0].label, "Team Catalog Disabled");
        assert!(!updated.sources[0].enabled);
        assert!(!updated.sources[0].network_allowed);

        let deleted = delete_source(&conn, SourceDeleteRequest { id }).expect("source deletes");
        assert_eq!(deleted.summary.total, 0);
    }
}
