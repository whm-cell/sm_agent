use serde_json::{json, Map, Value};

use crate::catalog::{CatalogItemDraft, CatalogItemType};
use crate::error::AppError;
use crate::redaction;

const MAX_REGISTRY_ITEMS: usize = 500;
const MAX_GITHUB_REPOSITORIES: usize = 100;
const MAX_OPEN_SKILLS_ITEMS: usize = 500;
const MAX_CATALOG_ID_LENGTH: usize = 120;
const MAX_CATALOG_NAME_LENGTH: usize = 120;
const MAX_CATALOG_SUMMARY_LENGTH: usize = 500;
const MAX_METADATA_TEXT_LENGTH: usize = 240;
const MAX_METADATA_LIST_ITEMS: usize = 8;

pub(crate) fn parse_official_registry_catalog(
    source_id: &str,
    json_text: &str,
) -> Result<Vec<CatalogItemDraft>, AppError> {
    let value = serde_json::from_str::<Value>(json_text)
        .map_err(|_| AppError::validation("Official Registry fixture is not valid JSON."))?;
    let servers = registry_servers(&value)?;

    if servers.len() > MAX_REGISTRY_ITEMS {
        return Err(AppError::validation(
            "Official Registry fixture contains too many servers.",
        ));
    }

    servers
        .iter()
        .map(|server| official_registry_server_to_catalog_item(source_id, server))
        .collect()
}

pub(crate) fn parse_github_repository_catalog(
    source_id: &str,
    json_text: &str,
) -> Result<Vec<CatalogItemDraft>, AppError> {
    let value = serde_json::from_str::<Value>(json_text)
        .map_err(|_| AppError::validation("GitHub repository fixture is not valid JSON."))?;
    let repositories = github_repositories(&value)?;

    if repositories.len() > MAX_GITHUB_REPOSITORIES {
        return Err(AppError::validation(
            "GitHub repository fixture contains too many repositories.",
        ));
    }

    repositories
        .into_iter()
        .map(|repository| github_repository_to_catalog_item(source_id, repository))
        .collect()
}

pub(crate) fn parse_open_skills_catalog(
    source_id: &str,
    json_text: &str,
) -> Result<Vec<CatalogItemDraft>, AppError> {
    let value = serde_json::from_str::<Value>(json_text)
        .map_err(|_| AppError::validation("Open Skills catalog fixture is not valid JSON."))?;

    if requires_authentication(&value) {
        return Err(open_skills_auth_error());
    }

    let skills = open_skills_items(&value)?;
    if skills.len() > MAX_OPEN_SKILLS_ITEMS {
        return Err(AppError::validation(
            "Open Skills catalog fixture contains too many skills.",
        ));
    }

    skills
        .iter()
        .map(|skill| {
            if requires_authentication(skill) {
                return Err(open_skills_auth_error());
            }
            open_skills_skill_to_catalog_item(source_id, skill)
        })
        .collect()
}

fn registry_servers(value: &Value) -> Result<Vec<&Value>, AppError> {
    if let Some(servers) = value.get("servers").and_then(Value::as_array) {
        return Ok(servers.iter().collect());
    }
    if let Some(data) = value.get("data").and_then(Value::as_array) {
        return Ok(data.iter().collect());
    }
    if value.as_object().is_some() && value.get("name").is_some() {
        return Ok(vec![value]);
    }

    Err(AppError::validation(
        "Official Registry fixture must include a servers array.",
    ))
}

fn github_repositories(value: &Value) -> Result<Vec<GitHubRepositoryFixture<'_>>, AppError> {
    if let Some(repositories) = value.get("repositories").and_then(Value::as_array) {
        return repositories
            .iter()
            .map(|repository| {
                Ok(GitHubRepositoryFixture {
                    repository,
                    readme: None,
                    latest_release: None,
                })
            })
            .collect();
    }

    let repository = value.get("repository").unwrap_or(value);
    Ok(vec![GitHubRepositoryFixture {
        repository,
        readme: value.get("readme"),
        latest_release: value
            .get("latestRelease")
            .or_else(|| value.get("latest_release")),
    }])
}

fn open_skills_items(value: &Value) -> Result<Vec<&Value>, AppError> {
    for key in ["skills", "items", "data"] {
        if let Some(skills) = value.get(key).and_then(Value::as_array) {
            return Ok(skills.iter().collect());
        }
    }

    if value.as_object().is_some()
        && (value.get("name").is_some()
            || value.get("id").is_some()
            || value.get("slug").is_some()
            || value.get("packageName").is_some())
    {
        return Ok(vec![value]);
    }

    Err(AppError::validation(
        "Open Skills catalog fixture must include a skills array.",
    ))
}

fn official_registry_server_to_catalog_item(
    source_id: &str,
    server: &Value,
) -> Result<CatalogItemDraft, AppError> {
    let object = server
        .as_object()
        .ok_or_else(|| AppError::validation("Official Registry server entry must be an object."))?;
    let name = required_string(
        object,
        &["name", "id"],
        "Official Registry server name is missing.",
    )?;
    let summary = optional_string(object, &["description", "summary"]).unwrap_or_default();
    let package_names = package_names(object.get("packages"));
    let repository_url = object
        .get("repository")
        .and_then(|repository| {
            repository
                .get("url")
                .or_else(|| repository.get("source"))
                .or_else(|| repository.get("homepage"))
        })
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());

    Ok(CatalogItemDraft {
        id: catalog_id(source_id, &name),
        source_id: source_id.to_string(),
        name: bounded_display(&name, MAX_CATALOG_NAME_LENGTH),
        item_type: CatalogItemType::McpServer,
        summary: bounded_display(&summary, MAX_CATALOG_SUMMARY_LENGTH),
        metadata: json!({
            "adapter": "officialRegistry",
            "registryName": name,
            "version": optional_string(object, &["version"]),
            "packageNames": package_names,
            "repositoryUrl": repository_url
        }),
    })
}

fn github_repository_to_catalog_item(
    source_id: &str,
    fixture: GitHubRepositoryFixture<'_>,
) -> Result<CatalogItemDraft, AppError> {
    let object = fixture.repository.as_object().ok_or_else(|| {
        AppError::validation("GitHub repository fixture entry must be an object.")
    })?;
    let full_name = required_string(
        object,
        &["full_name", "fullName"],
        "GitHub repository full_name is missing.",
    )?;
    let description = optional_string(object, &["description"]).unwrap_or_default();
    let homepage = optional_string(object, &["html_url", "htmlUrl", "homepage"]);
    let language = optional_string(object, &["language"]);
    let topics = object
        .get("topics")
        .and_then(Value::as_array)
        .map(|topics| {
            topics
                .iter()
                .filter_map(Value::as_str)
                .map(|topic| bounded_metadata_text(topic))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    Ok(CatalogItemDraft {
        id: catalog_id(source_id, &full_name),
        source_id: source_id.to_string(),
        name: bounded_display(&full_name, MAX_CATALOG_NAME_LENGTH),
        item_type: CatalogItemType::McpServer,
        summary: bounded_display(&description, MAX_CATALOG_SUMMARY_LENGTH),
        metadata: json!({
            "adapter": "gitHubRepository",
            "fullName": full_name,
            "htmlUrl": homepage,
            "language": language,
            "topics": topics,
            "stargazersCount": object.get("stargazers_count").and_then(Value::as_u64),
            "pushedAt": optional_string(object, &["pushed_at", "pushedAt"]),
            "defaultBranch": optional_string(object, &["default_branch", "defaultBranch"]),
            "license": license_name(object.get("license")),
            "readmeExcerpt": readme_excerpt(fixture.readme),
            "latestReleaseTag": latest_release_tag(fixture.latest_release)
        }),
    })
}

fn open_skills_skill_to_catalog_item(
    source_id: &str,
    skill: &Value,
) -> Result<CatalogItemDraft, AppError> {
    let object = skill.as_object().ok_or_else(|| {
        AppError::validation("Open Skills catalog skill entry must be an object.")
    })?;
    let name = required_string(
        object,
        &["name", "id", "slug", "packageName", "package"],
        "Open Skills catalog skill name is missing.",
    )?;
    let summary = optional_string(object, &["description", "summary"]).unwrap_or_default();
    let safe_name = bounded_display(&name, MAX_CATALOG_NAME_LENGTH);
    let source_url = bounded_optional_metadata_string(
        object,
        &[
            "sourceUrl",
            "source_url",
            "repositoryUrl",
            "repository_url",
            "homepage",
            "url",
        ],
    );
    let package_name =
        bounded_optional_metadata_string(object, &["packageName", "package_name", "package"]);

    Ok(CatalogItemDraft {
        id: catalog_id(source_id, &safe_name),
        source_id: source_id.to_string(),
        name: safe_name.clone(),
        item_type: CatalogItemType::AgentSkill,
        summary: bounded_display(&summary, MAX_CATALOG_SUMMARY_LENGTH),
        metadata: json!({
            "adapter": "openSkillsCatalog",
            "skillName": safe_name,
            "packageName": package_name,
            "sourceUrl": source_url,
            "keywords": metadata_values(object, &["keywords", "tags"]),
            "capabilities": metadata_values(object, &["capabilities"]),
            "domains": metadata_values(object, &["domains", "categories"]),
            "tools": metadata_values(object, &["tools", "tooling"]),
            "installCount": object.get("installCount").or_else(|| object.get("installs")).and_then(Value::as_u64),
            "sourceReputation": bounded_optional_metadata_string(object, &["sourceReputation", "reputation"]),
            "auditStatus": bounded_optional_metadata_string(object, &["auditStatus", "audit_status"])
        }),
    })
}

struct GitHubRepositoryFixture<'a> {
    repository: &'a Value,
    readme: Option<&'a Value>,
    latest_release: Option<&'a Value>,
}

fn package_names(packages: Option<&Value>) -> Vec<String> {
    packages
        .and_then(Value::as_array)
        .map(|packages| {
            packages
                .iter()
                .filter_map(|package| {
                    package
                        .get("name")
                        .or_else(|| package.get("package"))
                        .and_then(Value::as_str)
                })
                .map(bounded_metadata_text)
                .collect()
        })
        .unwrap_or_default()
}

fn license_name(license: Option<&Value>) -> Option<String> {
    license
        .and_then(|license| license.get("name").or_else(|| license.get("spdx_id")))
        .and_then(Value::as_str)
        .map(bounded_metadata_text)
}

fn readme_excerpt(readme: Option<&Value>) -> Option<String> {
    let text = match readme? {
        Value::String(value) => Some(value.as_str()),
        Value::Object(object) => object
            .get("text")
            .or_else(|| object.get("body"))
            .or_else(|| object.get("content"))
            .and_then(Value::as_str),
        _ => None,
    }?;

    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(bounded_metadata_text)
}

fn latest_release_tag(release: Option<&Value>) -> Option<String> {
    release
        .and_then(|release| release.get("tag_name").or_else(|| release.get("tagName")))
        .and_then(Value::as_str)
        .map(bounded_metadata_text)
}

fn metadata_values(object: &Map<String, Value>, keys: &[&str]) -> Vec<String> {
    let mut items = Vec::new();
    for key in keys {
        push_metadata_values(&mut items, object.get(*key));
        if items.len() >= MAX_METADATA_LIST_ITEMS {
            break;
        }
    }
    items
}

fn push_metadata_values(items: &mut Vec<String>, value: Option<&Value>) {
    if items.len() >= MAX_METADATA_LIST_ITEMS {
        return;
    }

    match value {
        Some(Value::Array(values)) => {
            for value in values {
                if let Some(text) = value.as_str() {
                    push_metadata_value(items, text);
                }
            }
        }
        Some(Value::String(text)) => {
            let trimmed = text.trim().trim_start_matches('[').trim_end_matches(']');
            let separator = if trimmed.contains(',') { ',' } else { '\n' };
            for value in trimmed.split(separator) {
                push_metadata_value(items, value);
            }
        }
        _ => {}
    }
}

fn push_metadata_value(items: &mut Vec<String>, value: &str) {
    if items.len() >= MAX_METADATA_LIST_ITEMS {
        return;
    }
    let value = value
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim()
        .to_string();
    if value.is_empty()
        || redaction::contains_sensitive_marker(&value)
        || contains_private_path_marker(&value)
    {
        return;
    }

    let safe = bounded_metadata_text(&value);
    if !safe.is_empty() && !items.contains(&safe) {
        items.push(safe);
    }
}

fn bounded_optional_metadata_string(object: &Map<String, Value>, keys: &[&str]) -> Option<String> {
    let value = optional_string(object, keys)?;
    if redaction::contains_sensitive_marker(&value) || contains_private_path_marker(&value) {
        return None;
    }
    Some(bounded_metadata_text(&value))
}

fn requires_authentication(value: &Value) -> bool {
    value
        .get("requiresAuth")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || value
            .get("authentication")
            .and_then(|authentication| authentication.get("required"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
}

fn open_skills_auth_error() -> AppError {
    AppError::validation(
        "Open Skills catalog requires authentication, but no credential boundary is configured.",
    )
}

fn contains_private_path_marker(value: &str) -> bool {
    value.contains("/Users/") || value.contains("/Volumes/") || value.contains("\\Users\\")
}

fn required_string(
    object: &Map<String, Value>,
    keys: &[&str],
    message: &str,
) -> Result<String, AppError> {
    optional_string(object, keys)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::validation(message))
}

fn optional_string(object: &Map<String, Value>, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|key| object.get(*key).and_then(Value::as_str))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn bounded_display(value: &str, max_chars: usize) -> String {
    bounded_text(&redaction::redact_for_display(value), max_chars)
}

fn bounded_metadata_text(value: &str) -> String {
    bounded_display(value, MAX_METADATA_TEXT_LENGTH)
}

fn bounded_text(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect::<String>()
}

fn catalog_id(source_id: &str, external_id: &str) -> String {
    let base = format!("{}-{}", slug_id(source_id), slug_id(external_id));
    bounded_text(&base, MAX_CATALOG_ID_LENGTH)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_registry_parser_converts_server_json_fixture() {
        let drafts = parse_official_registry_catalog(
            "official-mcp-registry",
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
            }"#,
        )
        .expect("official registry fixture should parse");

        assert_eq!(drafts.len(), 1);
        assert_eq!(
            drafts[0].id,
            "official-mcp-registry-io-github-example-filesystem"
        );
        assert_eq!(drafts[0].item_type, CatalogItemType::McpServer);
        assert_eq!(drafts[0].name, "io.github.example/filesystem");
        assert!(drafts[0].summary.contains("Filesystem MCP"));
        assert_eq!(drafts[0].metadata["adapter"], "officialRegistry");
    }

    #[test]
    fn official_registry_parser_reports_missing_name() {
        let err = parse_official_registry_catalog(
            "official-mcp-registry",
            r#"{"servers":[{"description":"missing name"}]}"#,
        )
        .expect_err("missing name should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
        assert!(err.message.contains("name"));
    }

    #[test]
    fn github_repository_parser_converts_repository_fixture() {
        let drafts = parse_github_repository_catalog(
            "github-team-repo",
            r##"{
              "repository": {
                "full_name": "modelcontextprotocol/servers",
                "description": "Reference MCP servers.",
                "html_url": "https://github.com/modelcontextprotocol/servers",
                "language": "TypeScript",
                "topics": ["mcp", "servers"],
                "stargazers_count": 1200,
                "pushed_at": "2026-06-16T00:00:00Z",
                "default_branch": "main",
                "license": {
                  "name": "MIT License"
                }
              },
              "readme": {
                "text": "# MCP Servers\nUntrusted README content is bounded."
              },
              "latestRelease": {
                "tag_name": "v1.2.3"
              }
            }"##,
        )
        .expect("github repository fixture should parse");

        assert_eq!(drafts.len(), 1);
        assert_eq!(
            drafts[0].id,
            "github-team-repo-modelcontextprotocol-servers"
        );
        assert_eq!(drafts[0].item_type, CatalogItemType::McpServer);
        assert_eq!(drafts[0].name, "modelcontextprotocol/servers");
        assert_eq!(drafts[0].metadata["adapter"], "gitHubRepository");
        assert_eq!(drafts[0].metadata["latestReleaseTag"], "v1.2.3");
    }

    #[test]
    fn github_repository_parser_reports_missing_full_name() {
        let err = parse_github_repository_catalog(
            "github-team-repo",
            r#"{"repository":{"description":"missing full_name"}}"#,
        )
        .expect_err("missing full_name should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
        assert!(err.message.contains("full_name"));
    }

    #[test]
    fn github_repository_parser_does_not_store_full_readme() {
        let drafts = parse_github_repository_catalog(
            "github-team-repo",
            r#"{
              "repository": {
                "full_name": "example/repo",
                "description": "Example repo."
              },
              "readme": "First line\nSecond line containing more untrusted content."
            }"#,
        )
        .expect("github repository fixture should parse");

        assert_eq!(drafts[0].metadata["readmeExcerpt"], "First line");
    }

    #[test]
    fn open_skills_parser_converts_bounded_skill_metadata() {
        let drafts = parse_open_skills_catalog(
            "open-skills",
            r#"{
              "skills": [
                {
                  "name": "browser-automation",
                  "description": "Automates browser research workflows.",
                  "keywords": ["browser automation", "token=abc123"],
                  "capabilities": "playwright, page inspection",
                  "domains": ["web research", "/Users/alice/private"],
                  "tools": ["browser"],
                  "installCount": 120,
                  "sourceReputation": "curated",
                  "auditStatus": "passed",
                  "sourceUrl": "https://github.com/example/browser-automation",
                  "packageName": "@skills/browser-automation"
                }
              ]
            }"#,
        )
        .expect("open skills fixture should parse");

        assert_eq!(drafts.len(), 1);
        assert_eq!(drafts[0].id, "open-skills-browser-automation");
        assert_eq!(drafts[0].item_type, CatalogItemType::AgentSkill);
        assert_eq!(drafts[0].metadata["adapter"], "openSkillsCatalog");
        assert_eq!(drafts[0].metadata["keywords"][0], "browser automation");
        assert_eq!(drafts[0].metadata["keywords"].as_array().unwrap().len(), 1);
        assert_eq!(drafts[0].metadata["capabilities"][0], "playwright");
        assert_eq!(drafts[0].metadata["capabilities"][1], "page inspection");
        assert_eq!(drafts[0].metadata["domains"][0], "web research");
        assert_eq!(drafts[0].metadata["domains"].as_array().unwrap().len(), 1);
        assert_eq!(drafts[0].metadata["installCount"], 120);
        assert_eq!(drafts[0].metadata["sourceReputation"], "curated");
        assert_eq!(drafts[0].metadata["auditStatus"], "passed");
    }

    #[test]
    fn open_skills_parser_reports_missing_skill_name() {
        let err = parse_open_skills_catalog(
            "open-skills",
            r#"{"skills":[{"description":"missing name"}]}"#,
        )
        .expect_err("missing skill name should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
        assert!(err.message.contains("name"));
    }

    #[test]
    fn open_skills_parser_fails_closed_when_authentication_required() {
        let err = parse_open_skills_catalog(
            "open-skills",
            r#"{
              "skills": [
                {
                  "name": "private-skill",
                  "authentication": {
                    "required": true
                  }
                }
              ]
            }"#,
        )
        .expect_err("authenticated catalog should fail closed");

        assert_eq!(err.code, "VALIDATION_ERROR");
        assert!(err.message.contains("authentication"));
    }
}
