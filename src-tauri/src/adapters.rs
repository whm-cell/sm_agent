use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use url::Url;

use crate::activity;
use crate::catalog::{self, CatalogItemDraft, CatalogItemType, CatalogState};
use crate::error::AppError;
use crate::network::{
    self, ConditionalRequestHeaders, FetchTextResult, NetworkTransport, ReqwestNetworkTransport,
};
use crate::redaction;
use crate::settings;
use crate::source_parsers::{
    parse_github_repository_catalog, parse_official_registry_catalog, parse_open_skills_catalog,
};
use crate::sources::{self, SourceKind, SourceSyncConfig};

const MAX_SKILL_SCAN_DEPTH: usize = 5;
const MAX_SKILL_FILES: usize = 200;
const MAX_SKILL_FILE_BYTES: u64 = 64 * 1024;
const MAX_CUSTOM_JSON_ITEMS: usize = 500;
const MAX_CATALOG_NAME_LENGTH: usize = 120;
const MAX_CATALOG_SUMMARY_LENGTH: usize = 500;
const MAX_SEARCH_MATERIAL_ITEMS: usize = 8;
const MAX_SEARCH_MATERIAL_LENGTH: usize = 120;

type CatalogParser = fn(&str, &str) -> Result<Vec<CatalogItemDraft>, AppError>;

trait SourceAdapter {
    fn sync(
        &self,
        conn: &Connection,
        source: &SourceSyncConfig,
    ) -> Result<AdapterSyncOutcome, AppError>;
}

struct LocalSkillDirectoryAdapter;
struct CustomJsonCatalogAdapter;

#[derive(Debug, Clone, PartialEq, Eq)]
struct AdapterSyncOutcome {
    drafts: Vec<CatalogItemDraft>,
    stale: bool,
    message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CachedSourceSyncPayload {
    body_text: String,
    etag: Option<String>,
    last_modified: Option<String>,
    age_seconds: i64,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceSyncRequest {
    pub source_id: String,
    #[serde(default)]
    pub force_refresh: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceSyncSummary {
    pub items_indexed: usize,
    pub stale: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceSyncState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub source_id: String,
    pub source_kind: SourceKind,
    pub summary: SourceSyncSummary,
    pub catalog: CatalogState,
}

pub fn sync_source(
    conn: &Connection,
    request: SourceSyncRequest,
) -> Result<SourceSyncState, AppError> {
    sync_source_with_transport(conn, request, &ReqwestNetworkTransport)
}

pub fn source_sync_uses_network(conn: &Connection, source_id: &str) -> Result<bool, AppError> {
    let source = sources::source_sync_config(conn, source_id)?;
    Ok(source
        .location
        .as_deref()
        .map(|location| location.trim().starts_with("https://"))
        .unwrap_or(false))
}

fn sync_source_with_transport<T: NetworkTransport>(
    conn: &Connection,
    request: SourceSyncRequest,
    network_transport: &T,
) -> Result<SourceSyncState, AppError> {
    let force_refresh = request.force_refresh;
    let source = sources::source_sync_config(conn, &request.source_id)?;
    if !source.enabled {
        return Err(AppError::validation("Source must be enabled before sync."));
    }

    let outcome = match source.kind {
        SourceKind::LocalSkillDirectory => LocalSkillDirectoryAdapter.sync(conn, &source)?,
        SourceKind::CustomJsonCatalog => CustomJsonCatalogAdapter.sync_with_transport(
            conn,
            &source,
            network_transport,
            force_refresh,
        )?,
        SourceKind::OfficialRegistry => sync_network_catalog(
            conn,
            &source,
            network_transport,
            RemoteCatalogKind::OfficialRegistry,
            force_refresh,
        )?,
        SourceKind::GitHubRepository => sync_network_catalog(
            conn,
            &source,
            network_transport,
            RemoteCatalogKind::GitHubRepository,
            force_refresh,
        )?,
        SourceKind::OpenSkillsCatalog => sync_network_catalog(
            conn,
            &source,
            network_transport,
            RemoteCatalogKind::OpenSkills,
            force_refresh,
        )?,
    };

    for draft in outcome.drafts {
        catalog::upsert_catalog_item(conn, draft)?;
    }

    let job_status = if outcome.stale { "stale" } else { "completed" };
    record_sync_job(conn, &source, job_status, &outcome.message)?;
    let event_type = if outcome.stale {
        "source_sync_stale"
    } else {
        "source_synced"
    };
    activity::record_activity(
        conn,
        event_type,
        &format!("{}: {}", outcome.message, source.label),
        json!({"sourceId": source.id, "sourceKind": source.kind.as_str(), "stale": outcome.stale}),
    )?;

    let catalog = catalog::list_catalog(conn)?;
    let items_indexed = catalog
        .items
        .iter()
        .filter(|item| item.source_id == source.id)
        .count();

    Ok(SourceSyncState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        source_id: source.id,
        source_kind: source.kind,
        summary: SourceSyncSummary {
            items_indexed,
            stale: outcome.stale,
            message: outcome.message,
        },
        catalog,
    })
}

impl SourceAdapter for LocalSkillDirectoryAdapter {
    fn sync(
        &self,
        _conn: &Connection,
        source: &SourceSyncConfig,
    ) -> Result<AdapterSyncOutcome, AppError> {
        let location = source
            .location
            .as_deref()
            .ok_or_else(|| AppError::validation("Local skill directory location is missing."))?;
        let root = expand_local_path(location);
        if !root.is_dir() {
            return Err(AppError::validation(
                "Local skill directory was not found or is not a directory.",
            ));
        }

        let mut skill_files = Vec::new();
        collect_skill_files(&root, 0, &mut skill_files)?;

        let drafts = skill_files
            .into_iter()
            .map(|path| skill_file_to_catalog_item(source, &path))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(AdapterSyncOutcome {
            drafts,
            stale: false,
            message: "Source sync completed from local metadata.".to_string(),
        })
    }
}

fn expand_local_path(location: &str) -> PathBuf {
    let location = location.trim();
    if location == "~" {
        if let Some(home) = env::var_os("HOME") {
            return PathBuf::from(home);
        }
    }
    if let Some(rest) = location.strip_prefix("~/") {
        if let Some(home) = env::var_os("HOME") {
            return PathBuf::from(home).join(rest);
        }
    }

    PathBuf::from(location)
}

impl SourceAdapter for CustomJsonCatalogAdapter {
    fn sync(
        &self,
        _conn: &Connection,
        source: &SourceSyncConfig,
    ) -> Result<AdapterSyncOutcome, AppError> {
        self.sync_local_file(source)
    }
}

impl CustomJsonCatalogAdapter {
    fn sync_with_transport<T: NetworkTransport>(
        &self,
        conn: &Connection,
        source: &SourceSyncConfig,
        transport: &T,
        force_refresh: bool,
    ) -> Result<AdapterSyncOutcome, AppError> {
        let location = source
            .location
            .as_deref()
            .ok_or_else(|| AppError::validation("Custom JSON catalog location is missing."))?;

        if location.starts_with("https://") {
            sync_network_catalog(
                conn,
                source,
                transport,
                RemoteCatalogKind::CustomJson,
                force_refresh,
            )
        } else {
            self.sync_local_file(source)
        }
    }

    fn sync_local_file(&self, source: &SourceSyncConfig) -> Result<AdapterSyncOutcome, AppError> {
        let location = source
            .location
            .as_deref()
            .ok_or_else(|| AppError::validation("Custom JSON catalog location is missing."))?;
        let path = Path::new(location);
        if !path.is_file() {
            return Err(AppError::validation(
                "Custom JSON catalog file was not found.",
            ));
        }
        let json_text = fs::read_to_string(path)
            .map_err(|_| AppError::validation("Custom JSON catalog file could not be read."))?;

        Ok(AdapterSyncOutcome {
            drafts: parse_custom_json_catalog(&source.id, &json_text)?,
            stale: false,
            message: "Source sync completed from local custom JSON.".to_string(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RemoteCatalogKind {
    CustomJson,
    OfficialRegistry,
    GitHubRepository,
    OpenSkills,
}

fn sync_network_catalog<T: NetworkTransport>(
    conn: &Connection,
    source: &SourceSyncConfig,
    transport: &T,
    kind: RemoteCatalogKind,
    force_refresh: bool,
) -> Result<AdapterSyncOutcome, AppError> {
    if !source.network_allowed {
        return Err(AppError::validation(
            "Source must allow network before sync.",
        ));
    }

    let settings = settings::load_state_or_fail_closed(conn);
    if !settings.settings.network_enabled {
        return Err(AppError::validation(
            "Network sync is disabled in Settings.",
        ));
    }

    let location = network_catalog_location(source, kind)?;
    let cache = load_source_sync_cache(conn, &source.id)?;
    let parser = remote_catalog_parser(kind);
    let label = remote_catalog_label(kind);

    if !force_refresh {
        if let Some(cache) = cache.as_ref() {
            if cache_is_fresh(cache, settings.settings.cache_ttl_minutes) {
                return stale_compatible_outcome(
                    &source.id,
                    cache,
                    false,
                    &format!("Source sync reused fresh {label} cache."),
                    parser,
                );
            }
        }
    }

    let conditional_headers = cache.as_ref().and_then(cache_to_conditional_headers);
    let fetched = network::fetch_https_text(transport, &location, conditional_headers);

    match fetched {
        Ok(FetchTextResult::Modified {
            body,
            final_url,
            etag,
            last_modified,
        }) => match parser(&source.id, &body) {
            Ok(drafts) => {
                save_source_sync_cache(
                    conn,
                    &source.id,
                    &final_url,
                    &body,
                    etag.as_deref(),
                    last_modified.as_deref(),
                )?;
                Ok(AdapterSyncOutcome {
                    drafts,
                    stale: false,
                    message: format!("Source sync completed from remote {label}."),
                })
            }
            Err(error) => stale_outcome_or_error(
                &source.id,
                cache.as_ref(),
                &format!(
                    "Source sync used stale {label} cache because the remote catalog was invalid."
                ),
                error,
                parser,
            ),
        },
        Ok(FetchTextResult::NotModified { final_url }) => {
            let Some(cache) = cache else {
                return Err(AppError::network(&format!(
                    "{label} was not modified but no local cache exists."
                )));
            };
            refresh_source_sync_cache_timestamp(conn, &source.id, &final_url)?;
            let cache = load_source_sync_cache(conn, &source.id)?.unwrap_or(cache);
            stale_compatible_outcome(
                &source.id,
                &cache,
                false,
                &format!("Source sync reused unchanged {label} cache."),
                parser,
            )
        }
        Err(error) => stale_outcome_or_error(
            &source.id,
            cache.as_ref(),
            &format!("Source sync used stale {label} cache because the remote fetch failed."),
            error,
            parser,
        ),
    }
}

fn network_catalog_location(
    source: &SourceSyncConfig,
    kind: RemoteCatalogKind,
) -> Result<String, AppError> {
    let location = source
        .location
        .as_deref()
        .ok_or_else(|| AppError::validation("Network source location is missing."))?;

    match kind {
        RemoteCatalogKind::CustomJson => Ok(location.to_string()),
        RemoteCatalogKind::OfficialRegistry => official_registry_servers_url(location),
        RemoteCatalogKind::GitHubRepository => github_repository_api_url(location),
        RemoteCatalogKind::OpenSkills => Ok(location.to_string()),
    }
}

fn official_registry_servers_url(location: &str) -> Result<String, AppError> {
    let mut parsed =
        Url::parse(location.trim()).map_err(|_| AppError::validation("Source URL is invalid."))?;
    let path = parsed.path().trim_end_matches('/');
    if path.is_empty() {
        parsed.set_path("/v0/servers");
    }
    Ok(parsed.to_string())
}

fn github_repository_api_url(location: &str) -> Result<String, AppError> {
    let parsed =
        Url::parse(location.trim()).map_err(|_| AppError::validation("Source URL is invalid."))?;
    let host = parsed
        .host_str()
        .map(|host| host.to_ascii_lowercase())
        .unwrap_or_default();
    let segments = parsed
        .path_segments()
        .map(|segments| segments.collect::<Vec<_>>())
        .unwrap_or_default();

    if host == "api.github.com" && segments.len() >= 3 && segments[0] == "repos" {
        return Ok(parsed.to_string());
    }

    if host == "github.com" && segments.len() >= 2 {
        let owner = segments[0].trim();
        let repository = segments[1].trim_end_matches(".git").trim();
        if !owner.is_empty() && !repository.is_empty() {
            return Ok(format!("https://api.github.com/repos/{owner}/{repository}"));
        }
    }

    Err(AppError::validation(
        "GitHub repository source location must target a github.com owner/repo URL.",
    ))
}

fn remote_catalog_parser(kind: RemoteCatalogKind) -> CatalogParser {
    match kind {
        RemoteCatalogKind::CustomJson => parse_custom_json_catalog,
        RemoteCatalogKind::OfficialRegistry => parse_official_registry_catalog,
        RemoteCatalogKind::GitHubRepository => parse_github_repository_catalog,
        RemoteCatalogKind::OpenSkills => parse_open_skills_catalog,
    }
}

fn remote_catalog_label(kind: RemoteCatalogKind) -> &'static str {
    match kind {
        RemoteCatalogKind::CustomJson => "custom JSON",
        RemoteCatalogKind::OfficialRegistry => "Official Registry",
        RemoteCatalogKind::GitHubRepository => "GitHub repository",
        RemoteCatalogKind::OpenSkills => "Open Skills",
    }
}

pub fn parse_custom_json_catalog(
    source_id: &str,
    json_text: &str,
) -> Result<Vec<CatalogItemDraft>, AppError> {
    let value = serde_json::from_str::<Value>(json_text)
        .map_err(|_| AppError::validation("Custom JSON catalog is not valid JSON."))?;
    let items = value
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::validation("Custom JSON catalog must include an items array."))?;

    if items.len() > MAX_CUSTOM_JSON_ITEMS {
        return Err(AppError::validation(
            "Custom JSON catalog contains too many items.",
        ));
    }

    items
        .iter()
        .map(|item| custom_json_item_to_catalog_item(source_id, item))
        .collect()
}

fn load_source_sync_cache(
    conn: &Connection,
    source_id: &str,
) -> Result<Option<CachedSourceSyncPayload>, AppError> {
    let result = conn.query_row(
        r#"
        SELECT
          body_text,
          etag,
          last_modified,
          COALESCE(
            CAST(strftime('%s', 'now') AS INTEGER) - CAST(strftime('%s', fetched_at) AS INTEGER),
            0
          )
        FROM source_sync_cache
        WHERE source_id = ?1
        "#,
        params![source_id],
        |row| {
            let age_seconds: i64 = row.get(3)?;
            Ok(CachedSourceSyncPayload {
                body_text: row.get(0)?,
                etag: row.get(1)?,
                last_modified: row.get(2)?,
                age_seconds: age_seconds.max(0),
            })
        },
    );

    match result {
        Ok(cache) => Ok(Some(cache)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(_) => Err(AppError::storage("Source sync cache could not be loaded.")),
    }
}

fn save_source_sync_cache(
    conn: &Connection,
    source_id: &str,
    final_url: &str,
    body_text: &str,
    etag: Option<&str>,
    last_modified: Option<&str>,
) -> Result<(), AppError> {
    conn.execute(
        r#"
        INSERT INTO source_sync_cache (
          source_id,
          final_url,
          body_text,
          etag,
          last_modified
        )
        VALUES (?1, ?2, ?3, ?4, ?5)
        ON CONFLICT(source_id) DO UPDATE SET
          final_url = excluded.final_url,
          body_text = excluded.body_text,
          etag = excluded.etag,
          last_modified = excluded.last_modified,
          fetched_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
          updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        "#,
        params![source_id, final_url, body_text, etag, last_modified],
    )
    .map_err(|_| AppError::storage("Source sync cache could not be saved."))?;

    Ok(())
}

fn refresh_source_sync_cache_timestamp(
    conn: &Connection,
    source_id: &str,
    final_url: &str,
) -> Result<(), AppError> {
    conn.execute(
        r#"
        UPDATE source_sync_cache
        SET
          final_url = ?1,
          fetched_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
          updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        WHERE source_id = ?2
        "#,
        params![final_url, source_id],
    )
    .map_err(|_| AppError::storage("Source sync cache could not be refreshed."))?;

    Ok(())
}

fn cache_to_conditional_headers(
    cache: &CachedSourceSyncPayload,
) -> Option<ConditionalRequestHeaders> {
    if cache.etag.is_none() && cache.last_modified.is_none() {
        return None;
    }

    Some(ConditionalRequestHeaders {
        etag: cache.etag.clone(),
        last_modified: cache.last_modified.clone(),
    })
}

fn cache_is_fresh(cache: &CachedSourceSyncPayload, cache_ttl_minutes: i64) -> bool {
    cache.age_seconds <= cache_ttl_minutes.saturating_mul(60)
}

fn stale_outcome_or_error(
    source_id: &str,
    cache: Option<&CachedSourceSyncPayload>,
    message: &str,
    error: AppError,
    parser: CatalogParser,
) -> Result<AdapterSyncOutcome, AppError> {
    match cache {
        Some(cache) => stale_compatible_outcome(source_id, cache, true, message, parser),
        None => Err(error),
    }
}

fn stale_compatible_outcome(
    source_id: &str,
    cache: &CachedSourceSyncPayload,
    stale: bool,
    message: &str,
    parser: CatalogParser,
) -> Result<AdapterSyncOutcome, AppError> {
    Ok(AdapterSyncOutcome {
        drafts: parser(source_id, &cache.body_text)?,
        stale,
        message: format!(
            "{message} Cache age: {}.",
            cache_age_summary(cache.age_seconds)
        ),
    })
}

fn cache_age_summary(age_seconds: i64) -> String {
    let age_seconds = age_seconds.max(0);
    if age_seconds < 60 {
        return "less than 1 minute".to_string();
    }

    let minutes = age_seconds / 60;
    if minutes < 60 {
        return pluralized_duration(minutes, "minute");
    }

    let hours = minutes / 60;
    if hours < 48 {
        return pluralized_duration(hours, "hour");
    }

    pluralized_duration(hours / 24, "day")
}

fn pluralized_duration(value: i64, unit: &str) -> String {
    if value == 1 {
        format!("1 {unit}")
    } else {
        format!("{value} {unit}s")
    }
}

fn collect_skill_files(
    directory: &Path,
    depth: usize,
    skill_files: &mut Vec<PathBuf>,
) -> Result<(), AppError> {
    if depth > MAX_SKILL_SCAN_DEPTH || skill_files.len() >= MAX_SKILL_FILES {
        return Ok(());
    }

    let mut entries = fs::read_dir(directory)
        .map_err(|_| AppError::validation("Local skill directory could not be read."))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| AppError::validation("Local skill directory could not be read."))?;
    entries.sort_by_key(|entry| entry.path());

    for entry in entries {
        if skill_files.len() >= MAX_SKILL_FILES {
            break;
        }

        let file_type = entry
            .file_type()
            .map_err(|_| AppError::validation("Local skill entry could not be read."))?;
        if file_type.is_symlink() {
            continue;
        }

        let path = entry.path();
        if file_type.is_dir() {
            collect_skill_files(&path, depth + 1, skill_files)?;
        } else if file_type.is_file() && is_skill_file(&path) {
            skill_files.push(path);
        }
    }

    Ok(())
}

fn skill_file_to_catalog_item(
    source: &SourceSyncConfig,
    path: &Path,
) -> Result<CatalogItemDraft, AppError> {
    let metadata = fs::metadata(path)
        .map_err(|_| AppError::validation("Local skill file could not be read."))?;
    if metadata.len() > MAX_SKILL_FILE_BYTES {
        return Err(AppError::validation(
            "Local skill file is too large to index.",
        ));
    }

    let content = fs::read_to_string(path)
        .map_err(|_| AppError::validation("Local skill file could not be read as text."))?;
    let parsed = parse_skill_markdown(&content, path);
    let content_hash = content_hash(&content);
    let parent = path.parent().unwrap_or_else(|| Path::new(""));

    Ok(CatalogItemDraft {
        id: format!("local-skill-{}", &content_hash[..16]),
        source_id: source.id.clone(),
        name: bounded_display(&parsed.name, MAX_CATALOG_NAME_LENGTH),
        item_type: CatalogItemType::AgentSkill,
        summary: bounded_display(&parsed.summary, MAX_CATALOG_SUMMARY_LENGTH),
        metadata: json!({
            "adapter": "localSkillDirectory",
            "contentHash": content_hash,
            "fileName": path.file_name().and_then(|name| name.to_str()).unwrap_or("SKILL.md"),
            "headings": parsed.headings,
            "useCases": parsed.use_cases,
            "keywords": parsed.keywords,
            "domains": parsed.domains,
            "tools": parsed.tools,
            "capabilities": parsed.capabilities,
            "hasScripts": parent.join("scripts").is_dir(),
            "hasReferences": parent.join("references").is_dir(),
            "hasAssets": parent.join("assets").is_dir()
        }),
    })
}

fn custom_json_item_to_catalog_item(
    source_id: &str,
    item: &Value,
) -> Result<CatalogItemDraft, AppError> {
    let object = item
        .as_object()
        .ok_or_else(|| AppError::validation("Custom JSON catalog item must be an object."))?;
    let external_id = required_string(object.get("id"), "Custom JSON catalog item id is missing.")?;
    let name = required_string(
        object.get("name"),
        "Custom JSON catalog item name is missing.",
    )?;
    let item_type = match required_string(
        object.get("type"),
        "Custom JSON catalog item type is missing.",
    )?
    .as_str()
    {
        "mcpServer" => CatalogItemType::McpServer,
        "agentSkill" => CatalogItemType::AgentSkill,
        _ => {
            return Err(AppError::validation(
                "Custom JSON catalog item type is invalid.",
            ));
        }
    };
    let summary = object
        .get("summary")
        .and_then(Value::as_str)
        .unwrap_or_default();

    Ok(CatalogItemDraft {
        id: format!("{}-{}", source_id, slug_id(&external_id)),
        source_id: source_id.to_string(),
        name: bounded_display(&name, MAX_CATALOG_NAME_LENGTH),
        item_type,
        summary: bounded_display(summary, MAX_CATALOG_SUMMARY_LENGTH),
        metadata: json!({
            "adapter": "customJsonCatalog",
            "externalId": external_id,
            "keywords": bounded_metadata_values(object.get("keywords")),
            "capabilities": bounded_metadata_values(object.get("capabilities")),
            "domains": bounded_metadata_values(object.get("domains")),
            "tools": bounded_metadata_values(object.get("tools")),
            "installCount": object.get("installCount").and_then(Value::as_u64),
            "sourceReputation": bounded_optional_metadata_string(object.get("sourceReputation")),
            "auditStatus": bounded_optional_metadata_string(object.get("auditStatus"))
        }),
    })
}

fn parse_skill_markdown(content: &str, path: &Path) -> ParsedSkillMarkdown {
    let (frontmatter, body) = split_frontmatter(content);
    let name = frontmatter
        .and_then(|text| frontmatter_value(text, "name"))
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| fallback_skill_name(path));
    let summary = frontmatter
        .and_then(|text| frontmatter_value(text, "description"))
        .or_else(|| first_body_summary(body))
        .unwrap_or_else(|| "Local Agent Skill metadata.".to_string());
    let headings = markdown_headings(body);
    let use_cases = markdown_use_cases(body);
    let keywords = frontmatter
        .map(|text| frontmatter_list_value(text, "keywords"))
        .unwrap_or_default();
    let domains = frontmatter
        .map(|text| frontmatter_list_value(text, "domains"))
        .unwrap_or_default();
    let tools = frontmatter
        .map(|text| frontmatter_list_value(text, "tools"))
        .unwrap_or_default();
    let capabilities = frontmatter
        .map(|text| frontmatter_list_value(text, "capabilities"))
        .unwrap_or_default();

    ParsedSkillMarkdown {
        name,
        summary,
        headings,
        use_cases,
        keywords,
        domains,
        tools,
        capabilities,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedSkillMarkdown {
    name: String,
    summary: String,
    headings: Vec<String>,
    use_cases: Vec<String>,
    keywords: Vec<String>,
    domains: Vec<String>,
    tools: Vec<String>,
    capabilities: Vec<String>,
}

fn split_frontmatter(content: &str) -> (Option<&str>, &str) {
    let Some(rest) = content.strip_prefix("---") else {
        return (None, content);
    };
    let rest = rest.strip_prefix('\n').unwrap_or(rest);
    let Some(end) = rest.find("\n---") else {
        return (None, content);
    };

    let frontmatter = &rest[..end];
    let body = rest[end + "\n---".len()..]
        .strip_prefix('\n')
        .unwrap_or(&rest[end + "\n---".len()..]);
    (Some(frontmatter), body)
}

fn frontmatter_value(frontmatter: &str, key: &str) -> Option<String> {
    frontmatter.lines().find_map(|line| {
        let (candidate_key, value) = line.split_once(':')?;
        if candidate_key.trim() != key {
            return None;
        }
        Some(unquote(value.trim()).to_string())
    })
}

fn frontmatter_list_value(frontmatter: &str, key: &str) -> Vec<String> {
    let Some(value) = frontmatter_value(frontmatter, key) else {
        return Vec::new();
    };

    bounded_search_material_list(&value)
}

fn first_body_summary(body: &str) -> Option<String> {
    body.lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'))
        .map(ToString::to_string)
}

fn markdown_headings(body: &str) -> Vec<String> {
    let mut headings = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim_start();
        if !trimmed.starts_with('#') {
            continue;
        }
        let heading = trimmed.trim_start_matches('#').trim();
        push_search_material(&mut headings, heading);
    }
    headings
}

fn markdown_use_cases(body: &str) -> Vec<String> {
    let mut use_cases = Vec::new();
    let mut in_search_section = false;

    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            let heading = trimmed.trim_start_matches('#').trim().to_ascii_lowercase();
            in_search_section = is_search_material_heading(&heading);
            continue;
        }

        let lower = trimmed.to_ascii_lowercase();
        if in_search_section || is_use_case_line(&lower) {
            push_search_material(&mut use_cases, clean_markdown_list_item(trimmed));
        }
    }

    use_cases
}

fn is_search_material_heading(heading: &str) -> bool {
    heading.contains("when to use")
        || heading.contains("use case")
        || heading.contains("capabilit")
        || heading.contains("trigger")
        || heading.contains("tool")
        || heading.contains("domain")
}

fn is_use_case_line(line_lower: &str) -> bool {
    line_lower.contains("use when")
        || line_lower.contains("use this skill")
        || line_lower.contains("trigger")
}

fn clean_markdown_list_item(value: &str) -> &str {
    value
        .trim_start_matches(|character: char| {
            character == '-' || character == '*' || character.is_ascii_digit() || character == '.'
        })
        .trim()
}

fn bounded_search_material_list(value: &str) -> Vec<String> {
    let trimmed = value.trim().trim_start_matches('[').trim_end_matches(']');
    let separator = if trimmed.contains(',') { ',' } else { '\n' };
    let mut items = Vec::new();
    for candidate in trimmed.split(separator) {
        push_search_material(&mut items, candidate);
    }
    items
}

fn bounded_metadata_values(value: Option<&Value>) -> Vec<String> {
    let mut items = Vec::new();
    match value {
        Some(Value::Array(values)) => {
            for value in values {
                if let Some(text) = value.as_str() {
                    push_search_material(&mut items, text);
                }
            }
        }
        Some(Value::String(text)) => {
            for value in bounded_search_material_list(text) {
                push_search_material(&mut items, &value);
            }
        }
        _ => {}
    }
    items
}

fn bounded_optional_metadata_string(value: Option<&Value>) -> Option<String> {
    let text = value.and_then(Value::as_str)?;
    sanitize_search_material(text)
}

fn push_search_material(items: &mut Vec<String>, value: &str) {
    if items.len() >= MAX_SEARCH_MATERIAL_ITEMS {
        return;
    }
    let Some(value) = sanitize_search_material(value) else {
        return;
    };
    if !items.contains(&value) {
        items.push(value);
    }
}

fn sanitize_search_material(value: &str) -> Option<String> {
    let value = unquote(value.trim());
    if value.is_empty()
        || redaction::contains_sensitive_marker(value)
        || contains_private_path_marker(value)
    {
        return None;
    }

    let safe = redaction::redact_for_display(value)
        .chars()
        .take(MAX_SEARCH_MATERIAL_LENGTH)
        .collect::<String>();
    let safe = safe.trim();
    if safe.is_empty() {
        None
    } else {
        Some(safe.to_string())
    }
}

fn bounded_display(value: &str, max_bytes: usize) -> String {
    let redacted = redaction::redact_for_display(value);
    bounded_bytes(redacted.trim(), max_bytes)
}

fn bounded_bytes(value: &str, max_bytes: usize) -> String {
    let mut output = String::new();
    let mut bytes = 0;
    for character in value.chars() {
        let character_bytes = character.len_utf8();
        if bytes + character_bytes > max_bytes {
            break;
        }
        output.push(character);
        bytes += character_bytes;
    }
    output
}

fn contains_private_path_marker(value: &str) -> bool {
    value.contains("/Users/") || value.contains("/Volumes/") || value.contains("\\Users\\")
}

fn required_string(value: Option<&Value>, message: &str) -> Result<String, AppError> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
        .ok_or_else(|| AppError::validation(message))
}

fn unquote(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .or_else(|| {
            value
                .strip_prefix('\'')
                .and_then(|value| value.strip_suffix('\''))
        })
        .unwrap_or(value)
}

fn fallback_skill_name(path: &Path) -> String {
    path.parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .unwrap_or("Local Skill")
        .replace('-', " ")
}

fn is_skill_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.eq_ignore_ascii_case("SKILL.md"))
        .unwrap_or(false)
}

fn content_hash(content: &str) -> String {
    let hash = Sha256::digest(content.as_bytes());
    format!("{hash:x}")
}

fn slug_id(value: &str) -> String {
    let slug = value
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

    if slug.is_empty() {
        "item".to_string()
    } else {
        slug
    }
}

fn record_sync_job(
    conn: &Connection,
    source: &SourceSyncConfig,
    status: &str,
    message: &str,
) -> Result<(), AppError> {
    let safe_message = redaction::redact_for_display(message);
    conn.execute(
        r#"
        INSERT INTO activity_jobs (id, job_type, status, safe_message, metadata_json, finished_at)
        VALUES (?1, ?2, ?3, ?4, ?5, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
        "#,
        params![
            generated_job_id(&source.id),
            "source_sync",
            status,
            safe_message,
            json!({"sourceId": source.id, "sourceKind": source.kind.as_str()}).to_string()
        ],
    )
    .map_err(|_| AppError::storage("Source sync job could not be recorded."))?;

    Ok(())
}

fn generated_job_id(source_id: &str) -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    format!("source-sync-{source_id}-{millis}")
}

fn requirement_ids() -> Vec<String> {
    vec!["REQ-003".to_string()]
}

fn workstream_ids() -> Vec<String> {
    vec!["WS-03".to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::{NetworkRequest, NetworkResponse};
    use crate::{settings, storage};
    use std::cell::RefCell;

    #[test]
    fn local_skill_directory_sync_indexes_skill_md_fixture() {
        let path = storage::test_database_path("adapter-local-skill");
        let conn = storage::open_database(&path).expect("test database should open");
        let root = std::env::temp_dir().join(format!(
            "mcp-skill-fixture-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time should work")
                .as_nanos()
        ));
        let skill_dir = root.join("browser-skill");
        fs::create_dir_all(skill_dir.join("scripts")).expect("fixture should create");
        fs::write(
            skill_dir.join("SKILL.md"),
            r#"---
name: Browser Skill
description: Indexes browser metadata without executing scripts.
keywords: [browser automation, design review]
domains: [web research]
tools: [playwright]
capabilities: [browser control]
---

# Browser Skill

## When to Use

- Use when a user needs repeatable browser automation workflows.
- Use when token=abc123 from /Users/alice/.env should never be indexed.
"#,
        )
        .expect("fixture should write");

        let sources = sources::create_source(
            &conn,
            sources::SourceCreateRequest {
                label: "Fixture Skills".to_string(),
                kind: SourceKind::LocalSkillDirectory,
                enabled: true,
                network_allowed: false,
                location: Some(root.to_string_lossy().to_string()),
            },
        )
        .expect("source should create");
        let source_id = sources.sources[0].id.clone();

        let state = sync_source(&conn, sync_request(source_id.clone()))
            .expect("local skill source should sync");

        assert_eq!(state.requirement_ids, vec!["REQ-003"]);
        assert_eq!(state.workstream_ids, vec!["WS-03"]);
        assert_eq!(state.summary.items_indexed, 1);
        assert!(state.catalog.items.iter().any(|item| {
            item.source_id == source_id
                && item.name == "Browser Skill"
                && item.item_type == CatalogItemType::AgentSkill
        }));
        let item = state
            .catalog
            .items
            .iter()
            .find(|item| item.source_id == source_id && item.name == "Browser Skill")
            .expect("indexed skill should be visible");
        assert!(item
            .metadata
            .capabilities
            .contains(&"browser automation".to_string()));
        assert!(item
            .metadata
            .capabilities
            .contains(&"web research".to_string()));
        assert!(item
            .metadata
            .capabilities
            .contains(&"playwright".to_string()));
        assert!(item
            .metadata
            .capabilities
            .iter()
            .any(|value| value.contains("repeatable browser automation")));
        let visible_metadata = format!("{:?}", item.metadata);
        assert!(!visible_metadata.contains("abc123"));
        assert!(!visible_metadata.contains("/Users/alice"));

        let second_state = sync_source(&conn, sync_request(source_id.clone()))
            .expect("repeated local skill source sync should upsert");
        let repeated_items = second_state
            .catalog
            .items
            .iter()
            .filter(|item| item.source_id == source_id && item.name == "Browser Skill")
            .count();
        assert_eq!(repeated_items, 1);

        fs::remove_dir_all(root).expect("fixture should clean up");
    }

    #[test]
    fn local_skill_directory_expands_home_shorthand() {
        let expanded = expand_local_path("~/.codex/skills");

        assert!(expanded.is_absolute());
        assert!(expanded.ends_with(".codex/skills"));
    }

    #[test]
    fn local_skill_directory_bounds_long_summary() {
        let path = storage::test_database_path("adapter-local-skill-long-summary");
        let conn = storage::open_database(&path).expect("test database should open");
        let root = std::env::temp_dir().join(format!(
            "mcp-skill-long-summary-fixture-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time should work")
                .as_nanos()
        ));
        let skill_dir = root.join("long-summary-skill");
        fs::create_dir_all(&skill_dir).expect("fixture should create");
        fs::write(
            skill_dir.join("SKILL.md"),
            format!(
                r#"---
name: Long Summary Skill
description: {}
---

# Long Summary Skill
"#,
                "A".repeat(700)
            ),
        )
        .expect("fixture should write");

        let sources = sources::create_source(
            &conn,
            sources::SourceCreateRequest {
                label: "Long Summary Skills".to_string(),
                kind: SourceKind::LocalSkillDirectory,
                enabled: true,
                network_allowed: false,
                location: Some(root.to_string_lossy().to_string()),
            },
        )
        .expect("source should create");

        let state = sync_source(&conn, sync_request(sources.sources[0].id.clone()))
            .expect("long summary skill source should sync");
        let item = state
            .catalog
            .items
            .iter()
            .find(|item| item.name == "Long Summary Skill")
            .expect("long summary skill should index");

        assert!(item.summary.len() <= MAX_CATALOG_SUMMARY_LENGTH);

        fs::remove_dir_all(root).expect("fixture should clean up");
    }

    #[test]
    fn custom_json_catalog_parser_converts_bounded_items() {
        let items = parse_custom_json_catalog(
            "custom-source",
            r#"{
              "items": [
                {
                  "id": "filesystem",
                  "name": "Filesystem MCP",
                  "type": "mcpServer",
                  "summary": "Cached MCP server metadata.",
                  "keywords": ["filesystem search", "token=abc123"],
                  "capabilities": ["read metadata"],
                  "domains": "local files, developer tools",
                  "tools": ["sqlite", "shell"],
                  "installCount": 42,
                  "sourceReputation": "curated",
                  "auditStatus": "passed"
                }
              ]
            }"#,
        )
        .expect("custom json should parse");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, "custom-source-filesystem");
        assert_eq!(items[0].item_type, CatalogItemType::McpServer);
        assert_eq!(items[0].metadata["keywords"][0], "filesystem search");
        assert_eq!(items[0].metadata["keywords"].as_array().unwrap().len(), 1);
        assert_eq!(items[0].metadata["domains"][0], "local files");
        assert_eq!(items[0].metadata["domains"][1], "developer tools");
        assert_eq!(items[0].metadata["tools"][0], "sqlite");
        assert_eq!(items[0].metadata["installCount"], 42);
        assert_eq!(items[0].metadata["sourceReputation"], "curated");
        assert_eq!(items[0].metadata["auditStatus"], "passed");
    }

    #[test]
    fn custom_json_catalog_parser_reports_understandable_errors() {
        let err = parse_custom_json_catalog("custom-source", r#"{"entries":[]}"#)
            .expect_err("missing items should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
        assert!(err.message.contains("items array"));
    }

    #[test]
    fn local_custom_json_catalog_sync_indexes_fixture() {
        let path = storage::test_database_path("adapter-custom-json");
        let conn = storage::open_database(&path).expect("test database should open");
        let root = std::env::temp_dir().join(format!(
            "mcp-custom-json-fixture-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time should work")
                .as_nanos()
        ));
        fs::create_dir_all(&root).expect("fixture should create");
        let catalog_path = root.join("catalog.json");
        fs::write(
            &catalog_path,
            r#"{
              "items": [
                {
                  "id": "filesystem",
                  "name": "Filesystem MCP",
                  "type": "mcpServer",
                  "summary": "Cached MCP server metadata."
                }
              ]
            }"#,
        )
        .expect("fixture should write");

        let sources = sources::create_source(
            &conn,
            sources::SourceCreateRequest {
                label: "Fixture Catalog".to_string(),
                kind: SourceKind::CustomJsonCatalog,
                enabled: true,
                network_allowed: false,
                location: Some(catalog_path.to_string_lossy().to_string()),
            },
        )
        .expect("source should create");

        let state = sync_source(&conn, sync_request(sources.sources[0].id.clone()))
            .expect("custom json source should sync");

        assert_eq!(state.summary.items_indexed, 1);
        assert_eq!(state.catalog.summary.mcp_servers, 1);

        fs::remove_dir_all(root).expect("fixture should clean up");
    }

    #[derive(Debug)]
    struct FakeTransport {
        responses: RefCell<Vec<Result<NetworkResponse, AppError>>>,
        requests: RefCell<Vec<NetworkRequest>>,
    }

    impl FakeTransport {
        fn new(responses: Vec<Result<NetworkResponse, AppError>>) -> Self {
            Self {
                responses: RefCell::new(responses),
                requests: RefCell::new(Vec::new()),
            }
        }
    }

    impl NetworkTransport for FakeTransport {
        fn get(&self, request: NetworkRequest) -> Result<NetworkResponse, AppError> {
            self.requests.borrow_mut().push(request);
            self.responses.borrow_mut().remove(0)
        }
    }

    fn network_response(status: u16, body: &str) -> NetworkResponse {
        NetworkResponse {
            status,
            location: None,
            etag: Some("\"catalog-v1\"".to_string()),
            last_modified: Some("Tue, 16 Jun 2026 00:00:00 GMT".to_string()),
            body: body.as_bytes().to_vec(),
        }
    }

    fn sync_request(source_id: String) -> SourceSyncRequest {
        SourceSyncRequest {
            source_id,
            force_refresh: false,
        }
    }

    fn force_sync_request(source_id: String) -> SourceSyncRequest {
        SourceSyncRequest {
            source_id,
            force_refresh: true,
        }
    }

    fn custom_json_body(item_id: &str, name: &str) -> String {
        format!(
            r#"{{
              "items": [
                {{
                  "id": "{item_id}",
                  "name": "{name}",
                  "type": "mcpServer",
                  "summary": "Fetched MCP server metadata."
                }}
              ]
            }}"#
        )
    }

    fn enable_network_settings(conn: &Connection) {
        settings::update_settings(
            conn,
            settings::SettingsUpdateRequest {
                locale: None,
                network_enabled: Some(true),
                manual_sync_only: None,
                ai_explain_enabled: None,
                cache_ttl_minutes: None,
                safe_output_policy: None,
            },
        )
        .expect("network settings should update");
    }

    fn set_cache_ttl_minutes(conn: &Connection, cache_ttl_minutes: i64) {
        settings::update_settings(
            conn,
            settings::SettingsUpdateRequest {
                locale: None,
                network_enabled: None,
                manual_sync_only: None,
                ai_explain_enabled: None,
                cache_ttl_minutes: Some(cache_ttl_minutes),
                safe_output_policy: None,
            },
        )
        .expect("cache ttl settings should update");
    }

    fn expire_source_sync_cache(conn: &Connection, source_id: &str) {
        conn.execute(
            r#"
            UPDATE source_sync_cache
            SET fetched_at = datetime('now', '-10 minutes')
            WHERE source_id = ?1
            "#,
            params![source_id],
        )
        .expect("cache timestamp should update");
    }

    fn create_https_custom_source(conn: &Connection, network_allowed: bool) -> String {
        let state = sources::create_source(
            conn,
            sources::SourceCreateRequest {
                label: "Team Catalog".to_string(),
                kind: SourceKind::CustomJsonCatalog,
                enabled: true,
                network_allowed,
                location: Some("https://example.test/catalog.json".to_string()),
            },
        )
        .expect("source should create");
        state.sources[0].id.clone()
    }

    fn create_network_source(
        conn: &Connection,
        kind: SourceKind,
        location: &str,
        network_allowed: bool,
    ) -> String {
        let state = sources::create_source(
            conn,
            sources::SourceCreateRequest {
                label: "Network Catalog".to_string(),
                kind,
                enabled: true,
                network_allowed,
                location: Some(location.to_string()),
            },
        )
        .expect("network source should create");
        state.sources[0].id.clone()
    }

    fn official_registry_body() -> &'static str {
        r#"{
          "servers": [
            {
              "name": "io.github.example/filesystem",
              "description": "Filesystem MCP server metadata.",
              "version": "1.0.0",
              "repository": {
                "url": "https://github.com/example/filesystem"
              },
              "packages": [
                {
                  "registry_name": "npm",
                  "name": "@example/mcp-filesystem"
                }
              ]
            }
          ]
        }"#
    }

    fn github_repository_body(full_name: &str) -> String {
        format!(
            r#"{{
              "full_name": "{full_name}",
              "description": "Reference MCP servers.",
              "html_url": "https://github.com/{full_name}",
              "language": "TypeScript",
              "topics": ["mcp", "servers"],
              "stargazers_count": 1200,
              "pushed_at": "2026-06-16T00:00:00Z",
              "default_branch": "main",
              "license": {{
                "name": "MIT License"
              }}
            }}"#
        )
    }

    fn open_skills_body(skill_name: &str) -> String {
        format!(
            r#"{{
              "skills": [
                {{
                  "name": "{skill_name}",
                  "description": "Automates browser research workflows.",
                  "keywords": ["browser automation", "token=abc123"],
                  "capabilities": ["playwright", "page inspection"],
                  "domains": ["web research", "/Users/alice/private"],
                  "tools": ["browser"],
                  "installCount": 120,
                  "sourceReputation": "curated",
                  "auditStatus": "passed",
                  "sourceUrl": "https://github.com/example/{skill_name}",
                  "packageName": "@skills/{skill_name}"
                }}
              ]
            }}"#
        )
    }

    #[test]
    fn custom_json_https_sync_requires_settings_network_enabled() {
        let path = storage::test_database_path("adapter-network-gated");
        let conn = storage::open_database(&path).expect("test database should open");
        let source_id = create_https_custom_source(&conn, true);
        let transport = FakeTransport::new(vec![Ok(network_response(
            200,
            &custom_json_body("filesystem", "Filesystem MCP"),
        ))]);

        let err = sync_source_with_transport(&conn, sync_request(source_id), &transport)
            .expect_err("network source should require enabled settings");

        assert_eq!(err.code, "VALIDATION_ERROR");
        assert!(err.message.contains("disabled"));
        assert!(transport.requests.borrow().is_empty());
    }

    #[test]
    fn custom_json_https_sync_requires_source_network_allowed() {
        let path = storage::test_database_path("adapter-network-source-gated");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        let source_id = create_https_custom_source(&conn, false);
        let transport = FakeTransport::new(vec![Ok(network_response(
            200,
            &custom_json_body("filesystem", "Filesystem MCP"),
        ))]);

        let err = sync_source_with_transport(&conn, sync_request(source_id), &transport)
            .expect_err("source network policy should be enforced");

        assert_eq!(err.code, "VALIDATION_ERROR");
        assert!(err.message.contains("allow network"));
        assert!(transport.requests.borrow().is_empty());
    }

    #[test]
    fn custom_json_https_sync_indexes_and_caches_fake_transport() {
        let path = storage::test_database_path("adapter-network-custom-json");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        let source_id = create_https_custom_source(&conn, true);
        let transport = FakeTransport::new(vec![Ok(network_response(
            200,
            &custom_json_body("filesystem", "Filesystem MCP"),
        ))]);

        let state = sync_source_with_transport(&conn, sync_request(source_id.clone()), &transport)
            .expect("network custom json should sync");

        assert!(!state.summary.stale);
        assert_eq!(state.summary.items_indexed, 1);
        assert!(state.catalog.items.iter().any(|item| {
            item.source_id == source_id
                && item.name == "Filesystem MCP"
                && item.item_type == CatalogItemType::McpServer
        }));

        let cached = load_source_sync_cache(&conn, &source_id)
            .expect("cache should load")
            .expect("cache should exist");
        assert!(cached.body_text.contains("Filesystem MCP"));
        assert_eq!(cached.etag, Some("\"catalog-v1\"".to_string()));
    }

    #[test]
    fn custom_json_https_sync_reuses_fresh_cache_without_fetching() {
        let path = storage::test_database_path("adapter-network-fresh-cache");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        set_cache_ttl_minutes(&conn, 5);
        let source_id = create_https_custom_source(&conn, true);
        let first_transport = FakeTransport::new(vec![Ok(network_response(
            200,
            &custom_json_body("filesystem", "Filesystem MCP"),
        ))]);
        sync_source_with_transport(&conn, sync_request(source_id.clone()), &first_transport)
            .expect("first sync should cache");

        let second_transport = FakeTransport::new(Vec::new());
        let state =
            sync_source_with_transport(&conn, sync_request(source_id.clone()), &second_transport)
                .expect("fresh cache should satisfy sync");

        assert!(!state.summary.stale);
        assert!(state.summary.message.contains("fresh custom JSON cache"));
        assert!(state.summary.message.contains("Cache age"));
        assert_eq!(state.summary.items_indexed, 1);
        assert!(second_transport.requests.borrow().is_empty());
    }

    #[test]
    fn custom_json_https_force_refresh_bypasses_fresh_cache() {
        let path = storage::test_database_path("adapter-network-force-refresh");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        set_cache_ttl_minutes(&conn, 5);
        let source_id = create_https_custom_source(&conn, true);
        let first_transport = FakeTransport::new(vec![Ok(network_response(
            200,
            &custom_json_body("filesystem", "Filesystem MCP"),
        ))]);
        sync_source_with_transport(&conn, sync_request(source_id.clone()), &first_transport)
            .expect("first sync should cache");

        let second_transport = FakeTransport::new(vec![Ok(network_response(
            200,
            &custom_json_body("filesystem", "Filesystem MCP v2"),
        ))]);
        let state = sync_source_with_transport(
            &conn,
            force_sync_request(source_id.clone()),
            &second_transport,
        )
        .expect("force refresh should fetch even with fresh cache");

        assert!(!state.summary.stale);
        assert!(state.summary.message.contains("remote custom JSON"));
        assert_eq!(state.summary.items_indexed, 1);
        assert_eq!(second_transport.requests.borrow().len(), 1);
        assert_eq!(
            second_transport.requests.borrow()[0]
                .conditional_headers
                .as_ref()
                .and_then(|headers| headers.etag.clone()),
            Some("\"catalog-v1\"".to_string())
        );
        assert!(state.catalog.items.iter().any(|item| {
            item.source_id == source_id
                && item.name == "Filesystem MCP v2"
                && item.item_type == CatalogItemType::McpServer
        }));
    }

    #[test]
    fn custom_json_https_sync_revalidates_expired_cache_on_not_modified() {
        let path = storage::test_database_path("adapter-network-not-modified");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        set_cache_ttl_minutes(&conn, 5);
        let source_id = create_https_custom_source(&conn, true);
        let first_transport = FakeTransport::new(vec![Ok(network_response(
            200,
            &custom_json_body("filesystem", "Filesystem MCP"),
        ))]);
        sync_source_with_transport(&conn, sync_request(source_id.clone()), &first_transport)
            .expect("first sync should cache");

        expire_source_sync_cache(&conn, &source_id);
        let second_transport = FakeTransport::new(vec![Ok(NetworkResponse {
            status: 304,
            location: None,
            etag: None,
            last_modified: None,
            body: Vec::new(),
        })]);
        let state =
            sync_source_with_transport(&conn, sync_request(source_id.clone()), &second_transport)
                .expect("304 should reuse cache");

        assert!(!state.summary.stale);
        assert_eq!(state.summary.items_indexed, 1);
        assert!(state
            .summary
            .message
            .contains("unchanged custom JSON cache"));
        assert_eq!(
            second_transport.requests.borrow()[0]
                .conditional_headers
                .as_ref()
                .and_then(|headers| headers.etag.clone()),
            Some("\"catalog-v1\"".to_string())
        );
    }

    #[test]
    fn custom_json_https_sync_uses_stale_cache_on_fetch_error() {
        let path = storage::test_database_path("adapter-network-stale");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        set_cache_ttl_minutes(&conn, 5);
        let source_id = create_https_custom_source(&conn, true);
        let first_transport = FakeTransport::new(vec![Ok(network_response(
            200,
            &custom_json_body("filesystem", "Filesystem MCP"),
        ))]);
        sync_source_with_transport(&conn, sync_request(source_id.clone()), &first_transport)
            .expect("first sync should cache");

        expire_source_sync_cache(&conn, &source_id);
        let failing_transport = FakeTransport::new(vec![Err(AppError::network(
            "Custom JSON catalog timed out.",
        ))]);
        let state =
            sync_source_with_transport(&conn, sync_request(source_id.clone()), &failing_transport)
                .expect("stale cache should satisfy failed fetch");

        assert!(state.summary.stale);
        assert!(state.summary.message.contains("stale"));
        assert!(state.summary.message.contains("Cache age"));
        assert_eq!(state.summary.items_indexed, 1);
    }

    #[test]
    fn custom_json_https_sync_without_cache_returns_network_error() {
        let path = storage::test_database_path("adapter-network-no-cache");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        let source_id = create_https_custom_source(&conn, true);
        let failing_transport = FakeTransport::new(vec![Err(AppError::network(
            "Custom JSON catalog timed out.",
        ))]);

        let err = sync_source_with_transport(&conn, sync_request(source_id), &failing_transport)
            .expect_err("missing cache should surface network error");

        assert_eq!(err.code, "NETWORK_ERROR");
    }

    #[test]
    fn official_registry_sync_requires_settings_network_enabled() {
        let path = storage::test_database_path("adapter-official-registry-gated");
        let conn = storage::open_database(&path).expect("test database should open");
        let source_id = create_network_source(
            &conn,
            SourceKind::OfficialRegistry,
            "https://registry.modelcontextprotocol.io",
            true,
        );
        let transport =
            FakeTransport::new(vec![Ok(network_response(200, official_registry_body()))]);

        let err = sync_source_with_transport(&conn, sync_request(source_id), &transport)
            .expect_err("official registry should require enabled settings");

        assert_eq!(err.code, "VALIDATION_ERROR");
        assert!(err.message.contains("disabled"));
        assert!(transport.requests.borrow().is_empty());
    }

    #[test]
    fn official_registry_sync_indexes_fake_transport() {
        let path = storage::test_database_path("adapter-official-registry");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        let source_id = create_network_source(
            &conn,
            SourceKind::OfficialRegistry,
            "https://registry.modelcontextprotocol.io",
            true,
        );
        let transport =
            FakeTransport::new(vec![Ok(network_response(200, official_registry_body()))]);

        let state = sync_source_with_transport(&conn, sync_request(source_id.clone()), &transport)
            .expect("official registry should sync from fake transport");

        assert!(!state.summary.stale);
        assert!(state.summary.message.contains("remote Official Registry"));
        assert_eq!(state.summary.items_indexed, 1);
        assert_eq!(
            transport.requests.borrow()[0].url,
            "https://registry.modelcontextprotocol.io/v0/servers"
        );
        assert!(state.catalog.items.iter().any(|item| {
            item.source_id == source_id && item.name == "io.github.example/filesystem"
        }));
    }

    #[test]
    fn github_repository_sync_normalizes_github_url_and_indexes_fake_transport() {
        let path = storage::test_database_path("adapter-github-repository");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        let source_id = create_network_source(
            &conn,
            SourceKind::GitHubRepository,
            "https://github.com/modelcontextprotocol/servers",
            true,
        );
        let body = github_repository_body("modelcontextprotocol/servers");
        let transport = FakeTransport::new(vec![Ok(network_response(200, &body))]);

        let state = sync_source_with_transport(&conn, sync_request(source_id.clone()), &transport)
            .expect("github repository should sync from fake transport");

        assert!(!state.summary.stale);
        assert!(state.summary.message.contains("remote GitHub repository"));
        assert_eq!(state.summary.items_indexed, 1);
        assert_eq!(
            transport.requests.borrow()[0].url,
            "https://api.github.com/repos/modelcontextprotocol/servers"
        );
        assert!(state.catalog.items.iter().any(|item| {
            item.source_id == source_id && item.name == "modelcontextprotocol/servers"
        }));
    }

    #[test]
    fn github_repository_sync_upserts_duplicate_repo_results() {
        let path = storage::test_database_path("adapter-github-dedupe");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        let source_id = create_network_source(
            &conn,
            SourceKind::GitHubRepository,
            "https://github.com/modelcontextprotocol/servers",
            true,
        );
        let body = r#"{
          "repositories": [
            {
              "full_name": "modelcontextprotocol/servers",
              "description": "Reference MCP servers."
            },
            {
              "full_name": "modelcontextprotocol/servers",
              "description": "Reference MCP servers."
            }
          ]
        }"#;
        let transport = FakeTransport::new(vec![Ok(network_response(200, body))]);

        let state = sync_source_with_transport(&conn, sync_request(source_id.clone()), &transport)
            .expect("github repository duplicates should sync through upsert");
        let repeated_items = state
            .catalog
            .items
            .iter()
            .filter(|item| {
                item.source_id == source_id && item.name == "modelcontextprotocol/servers"
            })
            .count();

        assert_eq!(state.summary.items_indexed, 1);
        assert_eq!(repeated_items, 1);
    }

    #[test]
    fn github_repository_sync_uses_stale_cache_on_fetch_error() {
        let path = storage::test_database_path("adapter-github-stale");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        set_cache_ttl_minutes(&conn, 5);
        let source_id = create_network_source(
            &conn,
            SourceKind::GitHubRepository,
            "https://github.com/modelcontextprotocol/servers",
            true,
        );
        let body = github_repository_body("modelcontextprotocol/servers");
        let first_transport = FakeTransport::new(vec![Ok(network_response(200, &body))]);
        sync_source_with_transport(&conn, sync_request(source_id.clone()), &first_transport)
            .expect("first github sync should cache");

        expire_source_sync_cache(&conn, &source_id);
        let failing_transport =
            FakeTransport::new(vec![Err(AppError::network("GitHub repository timed out."))]);
        let state =
            sync_source_with_transport(&conn, sync_request(source_id.clone()), &failing_transport)
                .expect("stale github cache should satisfy failed fetch");

        assert!(state.summary.stale);
        assert!(state
            .summary
            .message
            .contains("stale GitHub repository cache"));
        assert!(state.summary.message.contains("Cache age"));
        assert_eq!(state.summary.items_indexed, 1);
        assert_eq!(failing_transport.requests.borrow().len(), 1);
    }

    #[test]
    fn open_skills_sync_indexes_fake_transport() {
        let path = storage::test_database_path("adapter-open-skills");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        let source_id = create_network_source(
            &conn,
            SourceKind::OpenSkillsCatalog,
            "https://skills.example.test/catalog.json",
            true,
        );
        let body = open_skills_body("browser-automation");
        let transport = FakeTransport::new(vec![Ok(network_response(200, &body))]);

        let state = sync_source_with_transport(&conn, sync_request(source_id.clone()), &transport)
            .expect("open skills should sync from fake transport");

        assert!(!state.summary.stale);
        assert!(state.summary.message.contains("remote Open Skills"));
        assert_eq!(state.summary.items_indexed, 1);
        assert_eq!(
            transport.requests.borrow()[0].url,
            "https://skills.example.test/catalog.json"
        );
        let item = state
            .catalog
            .items
            .iter()
            .find(|item| item.source_id == source_id && item.name == "browser-automation")
            .expect("indexed open skill should be visible");
        assert_eq!(item.item_type, CatalogItemType::AgentSkill);
        assert!(item
            .metadata
            .capabilities
            .contains(&"browser automation".to_string()));
        assert!(item
            .metadata
            .capabilities
            .contains(&"playwright".to_string()));
        let visible_metadata = format!("{:?}", item.metadata);
        assert!(!visible_metadata.contains("abc123"));
        assert!(!visible_metadata.contains("/Users/alice"));
    }

    #[test]
    fn open_skills_sync_uses_stale_cache_on_fetch_error() {
        let path = storage::test_database_path("adapter-open-skills-stale");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        set_cache_ttl_minutes(&conn, 5);
        let source_id = create_network_source(
            &conn,
            SourceKind::OpenSkillsCatalog,
            "https://skills.example.test/catalog.json",
            true,
        );
        let body = open_skills_body("browser-automation");
        let first_transport = FakeTransport::new(vec![Ok(network_response(200, &body))]);
        sync_source_with_transport(&conn, sync_request(source_id.clone()), &first_transport)
            .expect("first open skills sync should cache");

        expire_source_sync_cache(&conn, &source_id);
        let failing_transport = FakeTransport::new(vec![Err(AppError::network(
            "Open Skills catalog timed out.",
        ))]);
        let state =
            sync_source_with_transport(&conn, sync_request(source_id.clone()), &failing_transport)
                .expect("stale open skills cache should satisfy failed fetch");

        assert!(state.summary.stale);
        assert!(state.summary.message.contains("stale Open Skills cache"));
        assert!(state.summary.message.contains("Cache age"));
        assert_eq!(state.summary.items_indexed, 1);
        assert_eq!(failing_transport.requests.borrow().len(), 1);
    }

    #[test]
    fn open_skills_sync_fails_closed_when_authentication_is_required() {
        let path = storage::test_database_path("adapter-open-skills-auth-required");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        let source_id = create_network_source(
            &conn,
            SourceKind::OpenSkillsCatalog,
            "https://skills.example.test/catalog.json",
            true,
        );
        let transport = FakeTransport::new(vec![Ok(network_response(
            200,
            r#"{"requiresAuth":true,"skills":[]}"#,
        ))]);

        let err = sync_source_with_transport(&conn, sync_request(source_id.clone()), &transport)
            .expect_err("authenticated open skills catalog should fail closed");

        assert_eq!(err.code, "VALIDATION_ERROR");
        assert!(err.message.contains("authentication"));
        assert!(load_source_sync_cache(&conn, &source_id)
            .expect("cache lookup should succeed")
            .is_none());
    }

    #[test]
    fn open_skills_sync_rejects_loopback_url_before_transport() {
        let path = storage::test_database_path("adapter-open-skills-loopback");
        let conn = storage::open_database(&path).expect("test database should open");
        enable_network_settings(&conn);
        let source_id = create_network_source(
            &conn,
            SourceKind::OpenSkillsCatalog,
            "https://127.0.0.1/catalog.json",
            true,
        );
        let transport = FakeTransport::new(vec![Ok(network_response(
            200,
            &open_skills_body("browser-automation"),
        ))]);

        let err = sync_source_with_transport(&conn, sync_request(source_id), &transport)
            .expect_err("loopback open skills source should fail network validation");

        assert_eq!(err.code, "VALIDATION_ERROR");
        assert!(err.message.contains("network boundary"));
        assert!(transport.requests.borrow().is_empty());
    }
}
