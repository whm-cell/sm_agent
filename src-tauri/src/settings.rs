use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::storage;

const MIN_CACHE_TTL_MINUTES: i64 = 5;
const MAX_CACHE_TTL_MINUTES: i64 = 10_080;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SafeOutputPolicy {
    Bounded,
    RedactedOnly,
}

impl SafeOutputPolicy {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Bounded => "bounded",
            Self::RedactedOnly => "redactedOnly",
        }
    }

    fn from_db(value: &str) -> Result<Self, AppError> {
        match value {
            "bounded" => Ok(Self::Bounded),
            "redactedOnly" => Ok(Self::RedactedOnly),
            _ => Err(AppError::storage("Local settings are corrupt.")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AppLocale {
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "en-US")]
    EnUs,
}

impl AppLocale {
    fn as_str(&self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::EnUs => "en-US",
        }
    }

    fn from_db(value: &str) -> Result<Self, AppError> {
        match value {
            "zh-CN" => Ok(Self::ZhCn),
            "en-US" => Ok(Self::EnUs),
            _ => Err(AppError::storage("Local settings are corrupt.")),
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SecretStatus {
    pub ai_provider_key_configured: bool,
    pub github_token_configured: bool,
    pub mcp_auth_token_configured: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub locale: AppLocale,
    pub network_enabled: bool,
    pub manual_sync_only: bool,
    pub ai_explain_enabled: bool,
    pub cache_ttl_minutes: i64,
    pub safe_output_policy: SafeOutputPolicy,
    pub secrets: SecretStatus,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum StorageHealth {
    Ok,
    FailClosed,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StorageSummary {
    pub health: StorageHealth,
    pub database_file_name: String,
    pub schema_version: i64,
    pub settings_initialized: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SettingsState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub settings: AppSettings,
    pub storage: StorageSummary,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SettingsUpdateRequest {
    pub locale: Option<AppLocale>,
    pub network_enabled: Option<bool>,
    pub manual_sync_only: Option<bool>,
    pub ai_explain_enabled: Option<bool>,
    pub cache_ttl_minutes: Option<i64>,
    pub safe_output_policy: Option<SafeOutputPolicy>,
}

impl AppSettings {
    pub fn defaults() -> Self {
        Self {
            locale: AppLocale::ZhCn,
            network_enabled: false,
            manual_sync_only: true,
            ai_explain_enabled: false,
            cache_ttl_minutes: 1440,
            safe_output_policy: SafeOutputPolicy::Bounded,
            secrets: SecretStatus {
                ai_provider_key_configured: false,
                github_token_configured: false,
                mcp_auth_token_configured: false,
            },
            updated_at: "not persisted".to_string(),
        }
    }
}

impl SettingsState {
    pub fn fail_closed(message: impl Into<String>) -> Self {
        Self {
            requirement_ids: requirement_ids(),
            workstream_ids: workstream_ids(),
            settings: AppSettings::defaults(),
            storage: StorageSummary {
                health: StorageHealth::FailClosed,
                database_file_name: storage::database_file_name(),
                schema_version: 0,
                settings_initialized: false,
                message: message.into(),
            },
        }
    }
}

pub fn load_state_or_fail_closed(conn: &Connection) -> SettingsState {
    load_state(conn).unwrap_or_else(|_| {
        SettingsState::fail_closed("Local settings are unavailable; network and AI are disabled.")
    })
}

pub fn load_state_or_fail_closed_with_secrets(
    conn: &Connection,
    secrets: SecretStatus,
) -> SettingsState {
    load_state_with_secrets(conn, secrets).unwrap_or_else(|_| {
        SettingsState::fail_closed("Local settings are unavailable; network and AI are disabled.")
    })
}

pub fn load_state(conn: &Connection) -> Result<SettingsState, AppError> {
    load_state_with_secrets(
        conn,
        SecretStatus {
            ai_provider_key_configured: false,
            github_token_configured: false,
            mcp_auth_token_configured: false,
        },
    )
}

pub fn load_state_with_secrets(
    conn: &Connection,
    secrets: SecretStatus,
) -> Result<SettingsState, AppError> {
    let mut settings = read_settings(conn)?;
    settings.secrets = secrets;

    Ok(SettingsState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        settings,
        storage: StorageSummary {
            health: StorageHealth::Ok,
            database_file_name: storage::database_file_name(),
            schema_version: storage::schema_version(conn)?,
            settings_initialized: true,
            message: "Local storage is initialized.".to_string(),
        },
    })
}

pub fn update_settings(
    conn: &Connection,
    request: SettingsUpdateRequest,
) -> Result<SettingsState, AppError> {
    let mut current = read_settings(conn)?;

    if let Some(locale) = request.locale {
        current.locale = locale;
    }
    if let Some(network_enabled) = request.network_enabled {
        current.network_enabled = network_enabled;
    }
    if let Some(manual_sync_only) = request.manual_sync_only {
        current.manual_sync_only = manual_sync_only;
    }
    if let Some(ai_explain_enabled) = request.ai_explain_enabled {
        current.ai_explain_enabled = ai_explain_enabled;
    }
    if let Some(cache_ttl_minutes) = request.cache_ttl_minutes {
        validate_cache_ttl(cache_ttl_minutes)?;
        current.cache_ttl_minutes = cache_ttl_minutes;
    }
    if let Some(safe_output_policy) = request.safe_output_policy {
        current.safe_output_policy = safe_output_policy;
    }

    conn.execute(
        r#"
        UPDATE app_settings
        SET
          network_enabled = ?1,
          manual_sync_only = ?2,
          ai_explain_enabled = ?3,
          cache_ttl_minutes = ?4,
          safe_output_policy = ?5,
          locale = ?6,
          updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        WHERE id = 1
        "#,
        params![
            bool_to_i64(current.network_enabled),
            bool_to_i64(current.manual_sync_only),
            bool_to_i64(current.ai_explain_enabled),
            current.cache_ttl_minutes,
            current.safe_output_policy.as_str(),
            current.locale.as_str()
        ],
    )
    .map_err(|_| AppError::storage("Local settings could not be updated."))?;

    load_state(conn)
}

pub fn reset_settings(conn: &Connection) -> Result<SettingsState, AppError> {
    conn.execute(
        r#"
        UPDATE app_settings
        SET
          network_enabled = 0,
          manual_sync_only = 1,
          ai_explain_enabled = 0,
          cache_ttl_minutes = 1440,
          safe_output_policy = 'bounded',
          locale = 'zh-CN',
          updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        WHERE id = 1
        "#,
        [],
    )
    .map_err(|_| AppError::storage("Local settings could not be reset."))?;

    load_state(conn)
}

fn read_settings(conn: &Connection) -> Result<AppSettings, AppError> {
    let raw = conn
        .query_row(
            r#"
            SELECT
              network_enabled,
              manual_sync_only,
              ai_explain_enabled,
              cache_ttl_minutes,
              safe_output_policy,
              locale,
              updated_at
            FROM app_settings
            WHERE id = 1
            "#,
            [],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                ))
            },
        )
        .map_err(|_| AppError::storage("Local settings could not be loaded."))?;

    let cache_ttl_minutes = raw.3;
    validate_cache_ttl(cache_ttl_minutes)
        .map_err(|_| AppError::storage("Local settings are corrupt."))?;

    Ok(AppSettings {
        locale: AppLocale::from_db(&raw.5)?,
        network_enabled: i64_to_bool(raw.0)?,
        manual_sync_only: i64_to_bool(raw.1)?,
        ai_explain_enabled: i64_to_bool(raw.2)?,
        cache_ttl_minutes,
        safe_output_policy: SafeOutputPolicy::from_db(&raw.4)?,
        secrets: SecretStatus {
            ai_provider_key_configured: false,
            github_token_configured: false,
            mcp_auth_token_configured: false,
        },
        updated_at: raw.6,
    })
}

fn validate_cache_ttl(cache_ttl_minutes: i64) -> Result<(), AppError> {
    if (MIN_CACHE_TTL_MINUTES..=MAX_CACHE_TTL_MINUTES).contains(&cache_ttl_minutes) {
        Ok(())
    } else {
        Err(AppError::validation(
            "Cache TTL must be between 5 minutes and 7 days.",
        ))
    }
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
        _ => Err(AppError::storage("Local settings are corrupt.")),
    }
}

fn requirement_ids() -> Vec<String> {
    vec!["REQ-002".to_string(), "REQ-007".to_string()]
}

fn workstream_ids() -> Vec<String> {
    vec!["WS-02".to_string(), "WS-07".to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage;

    #[test]
    fn migration_initializes_fail_closed_defaults() {
        let path = storage::test_database_path("settings-defaults");
        let conn = storage::open_database(&path).expect("test database should open");
        let state = load_state(&conn).expect("settings should load");

        assert_eq!(state.requirement_ids, vec!["REQ-002", "REQ-007"]);
        assert_eq!(state.workstream_ids, vec!["WS-02", "WS-07"]);
        assert_eq!(state.storage.schema_version, 2);
        assert_eq!(state.settings.locale, AppLocale::ZhCn);
        assert!(!state.settings.network_enabled);
        assert!(state.settings.manual_sync_only);
        assert!(!state.settings.ai_explain_enabled);
        assert_eq!(state.settings.cache_ttl_minutes, 1440);
    }

    #[test]
    fn app_locale_uses_bcp47_wire_values() {
        assert_eq!(
            serde_json::to_string(&AppLocale::ZhCn).expect("locale should serialize"),
            "\"zh-CN\""
        );
        assert_eq!(
            serde_json::from_str::<AppLocale>("\"en-US\"").expect("locale should deserialize"),
            AppLocale::EnUs
        );
        assert!(serde_json::from_str::<AppLocale>("\"zhCn\"").is_err());
    }

    #[test]
    fn settings_update_persists_across_reopen() {
        let path = storage::test_database_path("settings-update");
        {
            let conn = storage::open_database(&path).expect("test database should open");
            update_settings(
                &conn,
                SettingsUpdateRequest {
                    locale: Some(AppLocale::EnUs),
                    network_enabled: Some(true),
                    manual_sync_only: Some(false),
                    ai_explain_enabled: Some(true),
                    cache_ttl_minutes: Some(60),
                    safe_output_policy: Some(SafeOutputPolicy::RedactedOnly),
                },
            )
            .expect("settings should update");
        }

        let conn = storage::open_database(&path).expect("test database should reopen");
        let state = load_state(&conn).expect("settings should reload");

        assert!(state.settings.network_enabled);
        assert_eq!(state.settings.locale, AppLocale::EnUs);
        assert!(!state.settings.manual_sync_only);
        assert!(state.settings.ai_explain_enabled);
        assert_eq!(state.settings.cache_ttl_minutes, 60);
        assert_eq!(
            state.settings.safe_output_policy,
            SafeOutputPolicy::RedactedOnly
        );
        assert!(!state.settings.secrets.ai_provider_key_configured);
    }

    #[test]
    fn corrupt_settings_can_be_represented_as_fail_closed_state() {
        let state = SettingsState::fail_closed("Local settings are corrupt.");

        assert_eq!(state.storage.health, StorageHealth::FailClosed);
        assert!(!state.settings.network_enabled);
        assert!(!state.settings.ai_explain_enabled);
        assert!(state.settings.manual_sync_only);
        assert_eq!(state.settings.locale, AppLocale::ZhCn);
    }

    #[test]
    fn corrupt_settings_row_fails_closed_from_real_database_fixture() {
        let path = storage::test_database_path("settings-corrupt-row");
        let conn = storage::open_database(&path).expect("test database should open");

        conn.execute(
            r#"
            UPDATE app_settings
            SET
              network_enabled = 1,
              ai_explain_enabled = 1,
              cache_ttl_minutes = 1,
              safe_output_policy = 'unsafe',
              locale = 'pirate'
            WHERE id = 1
            "#,
            [],
        )
        .expect("test should corrupt persisted settings");

        let err = load_state(&conn).expect_err("corrupt settings should not load normally");
        let state = load_state_or_fail_closed(&conn);

        assert_eq!(err.code, "STORAGE_ERROR");
        assert_eq!(state.storage.health, StorageHealth::FailClosed);
        assert!(!state.settings.network_enabled);
        assert!(!state.settings.ai_explain_enabled);
        assert!(state.settings.manual_sync_only);
        assert_eq!(state.settings.cache_ttl_minutes, 1440);
        assert_eq!(state.settings.locale, AppLocale::ZhCn);
    }

    #[test]
    fn invalid_cache_ttl_is_rejected() {
        let path = storage::test_database_path("settings-invalid-ttl");
        let conn = storage::open_database(&path).expect("test database should open");
        let err = update_settings(
            &conn,
            SettingsUpdateRequest {
                locale: None,
                network_enabled: None,
                manual_sync_only: None,
                ai_explain_enabled: None,
                cache_ttl_minutes: Some(1),
                safe_output_policy: None,
            },
        )
        .expect_err("invalid cache ttl should fail");

        assert_eq!(err.code, "VALIDATION_ERROR");
    }

    #[test]
    fn settings_reset_restores_chinese_locale() {
        let path = storage::test_database_path("settings-reset-locale");
        let conn = storage::open_database(&path).expect("test database should open");

        update_settings(
            &conn,
            SettingsUpdateRequest {
                locale: Some(AppLocale::EnUs),
                network_enabled: Some(true),
                manual_sync_only: Some(false),
                ai_explain_enabled: Some(true),
                cache_ttl_minutes: Some(60),
                safe_output_policy: Some(SafeOutputPolicy::RedactedOnly),
            },
        )
        .expect("settings should update");

        let state = reset_settings(&conn).expect("settings should reset");

        assert_eq!(state.settings.locale, AppLocale::ZhCn);
        assert!(!state.settings.network_enabled);
        assert!(state.settings.manual_sync_only);
        assert!(!state.settings.ai_explain_enabled);
        assert_eq!(state.settings.safe_output_policy, SafeOutputPolicy::Bounded);
    }
}
