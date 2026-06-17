use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use reqwest::blocking::Client;
use reqwest::header::CONTENT_TYPE;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use tauri::{AppHandle, Manager};

use crate::error::AppError;
use crate::network::validate_https_network_url;
use crate::settings::SecretStatus;

const CREDENTIALS_SCHEMA_VERSION: &str = "mcp_skills_browser.ai_credentials.v1";
const CREDENTIALS_FILE_NAME: &str = "credentials.json";
const CREDENTIALS_PATH_ENV: &str = "MCP_SKILLS_BROWSER_AI_CREDENTIALS_PATH";
const MAX_API_KEY_CHARS: usize = 4096;
const PROVIDER_HTTP_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_PROVIDER_RESPONSE_BYTES: u64 = 64 * 1024;
const MAX_PROVIDER_PROMPT_CHARS: usize = 12_000;

pub const ZAI_GLM_4_7_FLASHX_PROFILE_ID: &str = "z-ai-glm-4.7-flashx";
pub const ZAI_CODING_GLM_4_7_PROFILE_ID: &str = "z-ai-coding-glm-4.7";
pub const DEFAULT_AI_PROVIDER_PROFILE_ID: &str = ZAI_CODING_GLM_4_7_PROFILE_ID;
pub const ZAI_VENDOR_NAME: &str = "Z.ai";
pub const ZAI_API_KEY_ENV: &str = "ZAI_API_KEY";
pub const ZAI_GENERAL_BASE_URL: &str = "https://api.z.ai/api/paas/v4/";
pub const ZAI_GENERAL_CHAT_COMPLETIONS_URL: &str = "https://api.z.ai/api/paas/v4/chat/completions";
pub const ZAI_CODING_BASE_URL: &str = "https://api.z.ai/api/coding/paas/v4/";
pub const ZAI_CODING_CHAT_COMPLETIONS_URL: &str =
    "https://api.z.ai/api/coding/paas/v4/chat/completions";
pub const ZAI_GLM_4_7_FLASHX_MODEL: &str = "glm-4.7-flashx";
pub const ZAI_CODING_GLM_4_7_MODEL: &str = "glm-4.7";

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ProviderKind {
    OpenAiCompatible,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AiProviderProfile {
    pub id: &'static str,
    pub vendor: &'static str,
    pub kind: ProviderKind,
    pub base_url: &'static str,
    pub chat_completions_url: &'static str,
    pub model: &'static str,
    pub api_key_env: &'static str,
    pub supports_streaming: bool,
    pub external_network: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AiProviderKeySetRequest {
    pub profile_id: String,
    pub api_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AiProviderKeyUnsetRequest {
    pub profile_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum AiProviderKeySourceKind {
    Env,
    File,
    Missing,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AiProviderKeyStatus {
    pub configured: bool,
    pub source: AiProviderKeySourceKind,
    pub source_token: String,
    pub env_var: &'static str,
    pub local_file_name: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AiProviderStatusState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub profiles: Vec<AiProviderProfile>,
    pub default_profile_id: &'static str,
    pub active_profile: AiProviderProfile,
    pub key: AiProviderKeyStatus,
    pub message: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedApiKey {
    pub key: String,
    pub source: AiProviderKeySourceKind,
}

#[derive(Clone)]
pub struct AiProviderHttpRequest {
    pub url: String,
    pub api_key: String,
    pub body: Value,
    pub timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiProviderHttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiProviderCompletionResult {
    pub provider_ref: String,
    pub content: String,
}

pub trait AiProviderTransport {
    fn post_chat_completion(
        &self,
        request: AiProviderHttpRequest,
    ) -> Result<AiProviderHttpResponse, AppError>;
}

#[derive(Debug, Clone, Copy)]
pub struct ReqwestAiProviderTransport;

impl AiProviderTransport for ReqwestAiProviderTransport {
    fn post_chat_completion(
        &self,
        request: AiProviderHttpRequest,
    ) -> Result<AiProviderHttpResponse, AppError> {
        let body = serde_json::to_vec(&request.body)
            .map_err(|_| AppError::network("AI provider request could not be serialized."))?;
        let client = Client::builder()
            .timeout(request.timeout)
            .build()
            .map_err(|_| AppError::network("AI provider client could not be initialized."))?;
        let mut response = client
            .post(&request.url)
            .bearer_auth(request.api_key)
            .header(CONTENT_TYPE, "application/json")
            .body(body)
            .send()
            .map_err(|_| AppError::network("AI provider request could not be completed."))?;
        let status = response.status().as_u16();
        let mut body = Vec::new();
        response
            .by_ref()
            .take(MAX_PROVIDER_RESPONSE_BYTES + 1)
            .read_to_end(&mut body)
            .map_err(|_| AppError::network("AI provider response could not be read."))?;

        Ok(AiProviderHttpResponse { status, body })
    }
}

pub fn provider_status(app: &AppHandle) -> Result<AiProviderStatusState, AppError> {
    let active_profile = default_profile();
    let path = default_credentials_path(app)?;
    let key = stored_api_key_status_at(&active_profile, &path)?;
    let message = if key.configured {
        "AI provider key source is configured; provider calls remain explicit.".to_string()
    } else {
        "No AI provider key source is configured.".to_string()
    };

    Ok(AiProviderStatusState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        profiles: built_in_profiles(),
        default_profile_id: DEFAULT_AI_PROVIDER_PROFILE_ID,
        active_profile,
        key,
        message,
    })
}

pub fn secret_status(app: &AppHandle) -> SecretStatus {
    let ai_provider_key_configured = provider_status(app)
        .map(|state| state.key.configured)
        .unwrap_or(false);

    SecretStatus {
        ai_provider_key_configured,
        github_token_configured: false,
        mcp_auth_token_configured: false,
    }
}

pub fn set_stored_api_key(
    app: &AppHandle,
    request: AiProviderKeySetRequest,
) -> Result<AiProviderStatusState, AppError> {
    let profile = profile_by_id(&request.profile_id)?;
    let path = default_credentials_path(app)?;
    set_stored_api_key_at(&profile, &request.api_key, &path)?;
    provider_status(app)
}

pub fn unset_stored_api_key(
    app: &AppHandle,
    request: AiProviderKeyUnsetRequest,
) -> Result<AiProviderStatusState, AppError> {
    let profile = profile_by_id(&request.profile_id)?;
    let path = default_credentials_path(app)?;
    unset_stored_api_key_at(&profile, &path)?;
    provider_status(app)
}

pub fn built_in_profiles() -> Vec<AiProviderProfile> {
    vec![zai_coding_glm_4_7_profile(), zai_glm_4_7_flashx_profile()]
}

pub fn default_profile() -> AiProviderProfile {
    zai_coding_glm_4_7_profile()
}

pub fn zai_glm_4_7_flashx_profile() -> AiProviderProfile {
    AiProviderProfile {
        id: ZAI_GLM_4_7_FLASHX_PROFILE_ID,
        vendor: ZAI_VENDOR_NAME,
        kind: ProviderKind::OpenAiCompatible,
        base_url: ZAI_GENERAL_BASE_URL,
        chat_completions_url: ZAI_GENERAL_CHAT_COMPLETIONS_URL,
        model: ZAI_GLM_4_7_FLASHX_MODEL,
        api_key_env: ZAI_API_KEY_ENV,
        supports_streaming: true,
        external_network: true,
    }
}

pub fn zai_coding_glm_4_7_profile() -> AiProviderProfile {
    AiProviderProfile {
        id: ZAI_CODING_GLM_4_7_PROFILE_ID,
        vendor: ZAI_VENDOR_NAME,
        kind: ProviderKind::OpenAiCompatible,
        base_url: ZAI_CODING_BASE_URL,
        chat_completions_url: ZAI_CODING_CHAT_COMPLETIONS_URL,
        model: ZAI_CODING_GLM_4_7_MODEL,
        api_key_env: ZAI_API_KEY_ENV,
        supports_streaming: true,
        external_network: true,
    }
}

pub fn profile_by_id(profile_id: &str) -> Result<AiProviderProfile, AppError> {
    built_in_profiles()
        .into_iter()
        .find(|profile| profile.id == profile_id)
        .ok_or_else(|| AppError::validation("Unknown AI provider profile."))
}

pub fn provider_ref(profile: &AiProviderProfile) -> String {
    format!("z-ai-openai-compatible:{}", profile.id)
}

pub fn complete_chat_with_transport(
    transport: &dyn AiProviderTransport,
    profile: &AiProviderProfile,
    api_key: &str,
    system_instruction: &str,
    user_content: &str,
) -> Result<AiProviderCompletionResult, AppError> {
    let validated_url = validate_https_network_url(profile.chat_completions_url)?;
    let response = transport.post_chat_completion(AiProviderHttpRequest {
        url: validated_url.url,
        api_key: api_key.to_string(),
        body: chat_completion_body(profile, system_instruction, user_content),
        timeout: PROVIDER_HTTP_TIMEOUT,
    })?;

    if response.body.len() as u64 > MAX_PROVIDER_RESPONSE_BYTES {
        return Err(AppError::network("AI provider response is too large."));
    }
    if !(200..=299).contains(&response.status) {
        return Err(provider_status_error(response.status));
    }

    let payload: Value = serde_json::from_slice(&response.body)
        .map_err(|_| AppError::network("AI provider response could not be parsed."))?;
    let content = payload
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .filter(|content| !content.trim().is_empty())
        .ok_or_else(|| AppError::network("AI provider response did not include mapped content."))?;

    Ok(AiProviderCompletionResult {
        provider_ref: provider_ref(profile),
        content: content.to_string(),
    })
}

fn provider_status_error(status: u16) -> AppError {
    match status {
        401 | 403 => {
            AppError::network("AI provider rejected the configured credentials or access policy.")
        }
        408 | 504 => AppError::network(
            "AI provider request timed out; retry later or use local explanation.",
        ),
        429 => AppError::network(
            "AI provider rate limit was reached; wait before retrying or use local explanation.",
        ),
        500..=599 => AppError::network(
            "AI provider is temporarily unavailable; retry later or use local explanation.",
        ),
        _ => AppError::network("AI provider returned an unsupported HTTP status."),
    }
}

pub fn default_credentials_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    if let Some(value) = non_empty_env(CREDENTIALS_PATH_ENV) {
        return Ok(PathBuf::from(value));
    }

    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|_| AppError::storage("The application data directory is unavailable."))?;
    Ok(data_dir.join(CREDENTIALS_FILE_NAME))
}

#[allow(dead_code)]
pub fn resolve_api_key(
    app: &AppHandle,
    profile: &AiProviderProfile,
) -> Result<ResolvedApiKey, AppError> {
    let path = default_credentials_path(app)?;
    resolve_api_key_at(profile, &path)
}

#[allow(dead_code)]
pub fn resolve_api_key_at(
    profile: &AiProviderProfile,
    path: &Path,
) -> Result<ResolvedApiKey, AppError> {
    if let Some(key) = non_empty_env(profile.api_key_env) {
        return Ok(ResolvedApiKey {
            key,
            source: AiProviderKeySourceKind::Env,
        });
    }

    if let Some(key) = read_profile_key(path, profile.id)? {
        return Ok(ResolvedApiKey {
            key,
            source: AiProviderKeySourceKind::File,
        });
    }

    Err(AppError::validation(
        "AI provider key is missing. Configure ZAI_API_KEY or save a local provider key.",
    ))
}

pub fn stored_api_key_status_at(
    profile: &AiProviderProfile,
    path: &Path,
) -> Result<AiProviderKeyStatus, AppError> {
    if non_empty_env(profile.api_key_env).is_some() {
        return Ok(AiProviderKeyStatus {
            configured: true,
            source: AiProviderKeySourceKind::Env,
            source_token: format!("env:{}", profile.api_key_env),
            env_var: profile.api_key_env,
            local_file_name: safe_file_name(path),
        });
    }

    if read_profile_key(path, profile.id)?.is_some() {
        return Ok(AiProviderKeyStatus {
            configured: true,
            source: AiProviderKeySourceKind::File,
            source_token: format!("file:{}", safe_file_name(path)),
            env_var: profile.api_key_env,
            local_file_name: safe_file_name(path),
        });
    }

    Ok(AiProviderKeyStatus {
        configured: false,
        source: AiProviderKeySourceKind::Missing,
        source_token: format!(
            "missing(env:{},file:{})",
            profile.api_key_env,
            safe_file_name(path)
        ),
        env_var: profile.api_key_env,
        local_file_name: safe_file_name(path),
    })
}

pub fn set_stored_api_key_at(
    profile: &AiProviderProfile,
    api_key: &str,
    path: &Path,
) -> Result<(), AppError> {
    let trimmed = api_key.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation("AI provider key cannot be empty."));
    }
    if trimmed.chars().count() > MAX_API_KEY_CHARS {
        return Err(AppError::validation("AI provider key is too long."));
    }

    let mut document = read_credentials_document(path)?;
    let profiles = ensure_object_field(&mut document, "profiles")?;
    let entry = profiles
        .entry(profile.id.to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    let entry_object = entry
        .as_object_mut()
        .ok_or_else(|| AppError::storage("The AI credentials file is corrupt."))?;
    entry_object.insert("api_key".to_string(), json!(trimmed));
    write_credentials_document(path, &document)
}

pub fn unset_stored_api_key_at(profile: &AiProviderProfile, path: &Path) -> Result<(), AppError> {
    let mut document = read_credentials_document(path)?;
    if let Some(profiles) = document.get_mut("profiles").and_then(Value::as_object_mut) {
        profiles.remove(profile.id);
    }
    write_credentials_document(path, &document)
}

fn read_profile_key(path: &Path, profile_id: &str) -> Result<Option<String>, AppError> {
    let document = read_credentials_document(path)?;
    Ok(document
        .get("profiles")
        .and_then(Value::as_object)
        .and_then(|profiles| profiles.get(profile_id))
        .and_then(Value::as_object)
        .and_then(|entry| entry.get("api_key"))
        .and_then(Value::as_str)
        .filter(|key| !key.is_empty())
        .map(str::to_string))
}

fn read_credentials_document(path: &Path) -> Result<Value, AppError> {
    if !path.exists() {
        return Ok(empty_credentials_document());
    }

    let text = fs::read_to_string(path)
        .map_err(|_| AppError::storage("The AI credentials file could not be read."))?;
    if text.trim().is_empty() {
        return Ok(empty_credentials_document());
    }

    serde_json::from_str(&text)
        .map_err(|_| AppError::storage("The AI credentials file is corrupt."))
}

fn empty_credentials_document() -> Value {
    json!({
        "schema_version": CREDENTIALS_SCHEMA_VERSION,
        "profiles": {}
    })
}

fn ensure_object_field<'a>(
    document: &'a mut Value,
    key: &str,
) -> Result<&'a mut Map<String, Value>, AppError> {
    let object = document
        .as_object_mut()
        .ok_or_else(|| AppError::storage("The AI credentials file is corrupt."))?;
    object
        .entry("schema_version".to_string())
        .or_insert_with(|| json!(CREDENTIALS_SCHEMA_VERSION));
    object
        .entry(key.to_string())
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| AppError::storage("The AI credentials file is corrupt."))
}

fn write_credentials_document(path: &Path, document: &Value) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|_| AppError::storage("The AI credentials directory could not be created."))?;
        set_private_dir_permissions(parent)?;
    }

    let text = serde_json::to_string_pretty(document)
        .map_err(|_| AppError::storage("The AI credentials file could not be serialized."))?;
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)
        .map_err(|_| AppError::storage("The AI credentials file could not be written."))?;
    set_private_file_permissions(&file)?;
    file.write_all(text.as_bytes())
        .map_err(|_| AppError::storage("The AI credentials file could not be written."))?;
    file.write_all(b"\n")
        .map_err(|_| AppError::storage("The AI credentials file could not be written."))?;
    Ok(())
}

#[cfg(unix)]
fn set_private_file_permissions(file: &fs::File) -> Result<(), AppError> {
    use std::os::unix::fs::PermissionsExt;

    file.set_permissions(fs::Permissions::from_mode(0o600))
        .map_err(|_| AppError::storage("The AI credentials file permissions could not be set."))
}

#[cfg(not(unix))]
fn set_private_file_permissions(_file: &fs::File) -> Result<(), AppError> {
    Ok(())
}

#[cfg(unix)]
fn set_private_dir_permissions(path: &Path) -> Result<(), AppError> {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).map_err(|_| {
        AppError::storage("The AI credentials directory permissions could not be set.")
    })
}

#[cfg(not(unix))]
fn set_private_dir_permissions(_path: &Path) -> Result<(), AppError> {
    Ok(())
}

fn safe_file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|value| value.to_str())
        .unwrap_or(CREDENTIALS_FILE_NAME)
        .to_string()
}

fn chat_completion_body(
    profile: &AiProviderProfile,
    system_instruction: &str,
    user_content: &str,
) -> Value {
    json!({
        "model": profile.model,
        "stream": false,
        "temperature": 0.2,
        "max_tokens": 512,
        "thinking": {
            "type": "disabled"
        },
        "response_format": {
            "type": "json_object"
        },
        "messages": [
            {
                "role": "system",
                "content": bounded_provider_text(system_instruction)
            },
            {
                "role": "user",
                "content": bounded_provider_text(user_content)
            }
        ]
    })
}

fn bounded_provider_text(value: &str) -> String {
    value.chars().take(MAX_PROVIDER_PROMPT_CHARS).collect()
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

fn requirement_ids() -> Vec<String> {
    vec!["REQ-006".to_string()]
}

fn workstream_ids() -> Vec<String> {
    vec!["WS-06".to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn test_credentials_path(name: &str) -> PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system time should be available")
            .as_nanos();
        std::env::temp_dir()
            .join("mcp-skills-browser-ai-provider-tests")
            .join(format!("{name}-{unique}.json"))
    }

    fn test_profile() -> AiProviderProfile {
        AiProviderProfile {
            api_key_env: "MCP_SKILLS_BROWSER_TEST_UNSET_API_KEY",
            ..default_profile()
        }
    }

    struct FakeProviderTransport {
        response: AiProviderHttpResponse,
        captured: RefCell<Option<AiProviderHttpRequest>>,
    }

    impl FakeProviderTransport {
        fn new(response_body: Value) -> Self {
            Self {
                response: AiProviderHttpResponse {
                    status: 200,
                    body: response_body.to_string().into_bytes(),
                },
                captured: RefCell::new(None),
            }
        }

        fn with_status(status: u16, body: &str) -> Self {
            Self {
                response: AiProviderHttpResponse {
                    status,
                    body: body.as_bytes().to_vec(),
                },
                captured: RefCell::new(None),
            }
        }
    }

    impl AiProviderTransport for FakeProviderTransport {
        fn post_chat_completion(
            &self,
            request: AiProviderHttpRequest,
        ) -> Result<AiProviderHttpResponse, AppError> {
            self.captured.replace(Some(request));
            Ok(self.response.clone())
        }
    }

    #[test]
    fn built_in_profiles_match_zai_openai_compatible_endpoints() {
        let profiles = built_in_profiles();

        assert_eq!(profiles[0].id, ZAI_CODING_GLM_4_7_PROFILE_ID);
        assert_eq!(
            profiles[0].chat_completions_url,
            ZAI_CODING_CHAT_COMPLETIONS_URL
        );
        assert_eq!(profiles[0].model, ZAI_CODING_GLM_4_7_MODEL);
        assert_eq!(profiles[1].id, ZAI_GLM_4_7_FLASHX_PROFILE_ID);
        assert_eq!(profiles[1].model, ZAI_GLM_4_7_FLASHX_MODEL);
    }

    #[test]
    fn provider_chat_completion_builds_openai_compatible_request_and_maps_content() {
        let profile = test_profile();
        let content = json!({
            "overview": "mapped provider content"
        })
        .to_string();
        let transport = FakeProviderTransport::new(json!({
            "id": "raw-response-id-not-saved",
            "choices": [
                {
                    "message": {
                        "content": content
                    }
                }
            ]
        }));

        let result = complete_chat_with_transport(
            &transport,
            &profile,
            "test-api-key",
            "system instruction",
            "user material",
        )
        .expect("provider completion should map content");
        let captured = transport
            .captured
            .borrow()
            .clone()
            .expect("request should be captured");

        assert_eq!(result.provider_ref, provider_ref(&profile));
        assert_eq!(result.content, content);
        assert_eq!(captured.url, profile.chat_completions_url);
        assert_eq!(captured.api_key, "test-api-key");
        assert_eq!(captured.body["model"], profile.model);
        assert_eq!(captured.body["stream"], false);
        assert_eq!(captured.body["thinking"]["type"], "disabled");
        assert_eq!(captured.body["response_format"]["type"], "json_object");
        assert_eq!(captured.body["messages"][0]["role"], "system");
        assert_eq!(captured.body["messages"][1]["role"], "user");
        assert!(captured.body["messages"][1]["content"]
            .as_str()
            .expect("user content should be a string")
            .contains("user material"));
    }

    #[test]
    fn provider_chat_completion_errors_do_not_expose_raw_body_or_key() {
        let profile = test_profile();
        let transport = FakeProviderTransport::with_status(
            429,
            "raw provider body with Authorization bearer test-api-key",
        );

        let error = complete_chat_with_transport(
            &transport,
            &profile,
            "test-api-key",
            "system instruction",
            "user material",
        )
        .expect_err("bad provider status should fail closed");
        let serialized = serde_json::to_string(&error).expect("error should serialize");

        assert_eq!(error.code, "NETWORK_ERROR");
        assert!(error.message.contains("rate limit"));
        assert!(error
            .remediation
            .as_deref()
            .unwrap_or_default()
            .contains("network"));
        assert!(!serialized.contains("test-api-key"));
        assert!(!serialized.contains("raw provider body"));
    }

    #[test]
    fn provider_chat_completion_auth_error_is_user_facing_without_raw_body() {
        let profile = test_profile();
        let transport = FakeProviderTransport::with_status(
            401,
            "raw provider body with Authorization bearer test-api-key",
        );

        let error = complete_chat_with_transport(
            &transport,
            &profile,
            "test-api-key",
            "system instruction",
            "user material",
        )
        .expect_err("auth provider status should fail closed");
        let serialized = serde_json::to_string(&error).expect("error should serialize");

        assert_eq!(error.code, "NETWORK_ERROR");
        assert!(error.message.contains("credentials"));
        assert!(!serialized.contains("test-api-key"));
        assert!(!serialized.contains("raw provider body"));
    }

    #[test]
    #[ignore = "requires MCP_SKILLS_BROWSER_RUN_ZAI_LIVE_SMOKE=1, ZAI_API_KEY, and external network"]
    fn provider_live_zai_short_probe_with_reqwest_transport() {
        if std::env::var("MCP_SKILLS_BROWSER_RUN_ZAI_LIVE_SMOKE")
            .ok()
            .as_deref()
            != Some("1")
        {
            eprintln!("skipping live provider smoke; set MCP_SKILLS_BROWSER_RUN_ZAI_LIVE_SMOKE=1");
            return;
        }
        let api_key = std::env::var(ZAI_API_KEY_ENV)
            .expect("ZAI_API_KEY is required for live provider smoke");
        let profile = default_profile();
        let transport = ReqwestAiProviderTransport;

        let result = complete_chat_with_transport(
            &transport,
            &profile,
            &api_key,
            "You are a connectivity probe. Return JSON only.",
            "Return exactly this JSON object: {\"probe\":\"sm-agent-provider-ok\"}",
        )
        .expect("live Z.ai short probe should complete through reqwest transport");
        let visible_result = format!("{} {}", result.provider_ref, result.content);

        assert_eq!(result.provider_ref, provider_ref(&profile));
        assert!(result.content.contains("sm-agent-provider-ok"));
        assert!(!visible_result.contains(&api_key));
        assert!(!visible_result.contains("Authorization"));
    }

    #[test]
    fn local_credentials_roundtrip_never_exposes_key_in_status() {
        let path = test_credentials_path("roundtrip");
        let profile = test_profile();

        let missing =
            stored_api_key_status_at(&profile, &path).expect("missing status should load");
        assert!(!missing.configured);
        assert_eq!(missing.source, AiProviderKeySourceKind::Missing);

        set_stored_api_key_at(&profile, "local-test-key", &path).expect("key should be saved");
        let status = stored_api_key_status_at(&profile, &path).expect("status should load");
        let serialized = serde_json::to_string(&status).expect("status should serialize");

        assert!(status.configured);
        assert_eq!(status.source, AiProviderKeySourceKind::File);
        assert!(!serialized.contains("local-test-key"));
        assert_eq!(
            resolve_api_key_at(&profile, &path)
                .expect("key should resolve")
                .key,
            "local-test-key"
        );

        unset_stored_api_key_at(&profile, &path).expect("key should unset");
        let status = stored_api_key_status_at(&profile, &path).expect("status should reload");
        assert!(!status.configured);
    }

    #[cfg(unix)]
    #[test]
    fn local_credentials_use_private_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let path = test_credentials_path("permissions");
        let profile = test_profile();
        set_stored_api_key_at(&profile, "local-test-key", &path).expect("key should be saved");

        let file_mode = fs::metadata(&path)
            .expect("credentials file should exist")
            .permissions()
            .mode()
            & 0o777;
        let dir_mode = fs::metadata(path.parent().expect("path should have parent"))
            .expect("credentials dir should exist")
            .permissions()
            .mode()
            & 0o777;

        assert_eq!(file_mode, 0o600);
        assert_eq!(dir_mode, 0o700);
    }
}
