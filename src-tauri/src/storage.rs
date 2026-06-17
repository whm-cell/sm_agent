use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use tauri::{AppHandle, Manager};

use crate::error::AppError;

const DB_FILE_NAME: &str = "mcp-skills-browser.sqlite3";

pub fn app_database_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|_| AppError::storage("The application data directory is unavailable."))?;
    Ok(data_dir.join(DB_FILE_NAME))
}

pub fn open_app_database(app: &AppHandle) -> Result<Connection, AppError> {
    let path = app_database_path(app)?;
    open_database(&path)
}

pub fn open_database(path: &Path) -> Result<Connection, AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|_| AppError::storage("The local data directory could not be created."))?;
    }

    let conn = Connection::open(path)
        .map_err(|_| AppError::storage("The local database could not be opened."))?;
    migrate(&conn)?;
    Ok(conn)
}

pub fn migrate(conn: &Connection) -> Result<(), AppError> {
    conn.execute_batch(
        r#"
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS app_settings (
          id INTEGER PRIMARY KEY CHECK (id = 1),
          network_enabled INTEGER NOT NULL DEFAULT 0,
          manual_sync_only INTEGER NOT NULL DEFAULT 1,
          ai_explain_enabled INTEGER NOT NULL DEFAULT 0,
          cache_ttl_minutes INTEGER NOT NULL DEFAULT 1440,
          safe_output_policy TEXT NOT NULL DEFAULT 'bounded',
          locale TEXT NOT NULL DEFAULT 'zh-CN',
          created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
        );

        CREATE TABLE IF NOT EXISTS sources (
          id TEXT PRIMARY KEY,
          label TEXT NOT NULL,
          kind TEXT NOT NULL,
          enabled INTEGER NOT NULL DEFAULT 0,
          network_allowed INTEGER NOT NULL DEFAULT 0,
          config_json TEXT NOT NULL DEFAULT '{}',
          created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
        );

        CREATE TABLE IF NOT EXISTS catalog_items (
          id TEXT PRIMARY KEY,
          source_id TEXT NOT NULL,
          name TEXT NOT NULL,
          item_type TEXT NOT NULL,
          summary TEXT NOT NULL DEFAULT '',
          metadata_json TEXT NOT NULL DEFAULT '{}',
          created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          FOREIGN KEY (source_id) REFERENCES sources(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS favorites (
          item_id TEXT PRIMARY KEY,
          note TEXT NOT NULL DEFAULT '',
          tags_json TEXT NOT NULL DEFAULT '[]',
          created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          FOREIGN KEY (item_id) REFERENCES catalog_items(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS health_checks (
          id TEXT PRIMARY KEY,
          item_id TEXT NOT NULL,
          status TEXT NOT NULL,
          safe_message TEXT NOT NULL DEFAULT '',
          metadata_json TEXT NOT NULL DEFAULT '{}',
          checked_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          FOREIGN KEY (item_id) REFERENCES catalog_items(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_health_checks_item_id
        ON health_checks(item_id);

        CREATE TABLE IF NOT EXISTS version_checks (
          id TEXT PRIMARY KEY,
          item_id TEXT NOT NULL,
          status TEXT NOT NULL,
          installed_version TEXT NOT NULL DEFAULT '',
          latest_version TEXT NOT NULL DEFAULT '',
          metadata_json TEXT NOT NULL DEFAULT '{}',
          checked_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          FOREIGN KEY (item_id) REFERENCES catalog_items(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_version_checks_item_id
        ON version_checks(item_id);

        CREATE TABLE IF NOT EXISTS explanations (
          id TEXT PRIMARY KEY,
          item_id TEXT NOT NULL,
          provider_ref TEXT NOT NULL DEFAULT '',
          summary TEXT NOT NULL DEFAULT '',
          risk_level TEXT NOT NULL DEFAULT 'unknown',
          input_metadata_json TEXT NOT NULL DEFAULT '{}',
          created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          FOREIGN KEY (item_id) REFERENCES catalog_items(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_explanations_item_id
        ON explanations(item_id);

        CREATE TABLE IF NOT EXISTS activity_jobs (
          id TEXT PRIMARY KEY,
          job_type TEXT NOT NULL,
          target_item_id TEXT,
          status TEXT NOT NULL,
          safe_message TEXT NOT NULL DEFAULT '',
          metadata_json TEXT NOT NULL DEFAULT '{}',
          started_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          finished_at TEXT,
          created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          FOREIGN KEY (target_item_id) REFERENCES catalog_items(id) ON DELETE SET NULL
        );

        CREATE INDEX IF NOT EXISTS idx_activity_jobs_target_item_id
        ON activity_jobs(target_item_id);

        CREATE TABLE IF NOT EXISTS source_sync_cache (
          source_id TEXT PRIMARY KEY,
          final_url TEXT NOT NULL DEFAULT '',
          body_text TEXT NOT NULL DEFAULT '',
          etag TEXT,
          last_modified TEXT,
          fetched_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
          FOREIGN KEY (source_id) REFERENCES sources(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS activity_events (
          id TEXT PRIMARY KEY,
          event_type TEXT NOT NULL,
          safe_message TEXT NOT NULL,
          metadata_json TEXT NOT NULL DEFAULT '{}',
          created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
        );

        "#,
    )
    .map_err(|_| AppError::storage("The local database schema could not be initialized."))?;

    ensure_app_settings_locale_column(conn)?;
    insert_default_settings(conn)?;
    conn.pragma_update(None, "user_version", 2)
        .map_err(|_| AppError::storage("The local database schema version could not be saved."))?;

    Ok(())
}

fn insert_default_settings(conn: &Connection) -> Result<(), AppError> {
    conn.execute(
        r#"
        INSERT OR IGNORE INTO app_settings (
          id,
          network_enabled,
          manual_sync_only,
          ai_explain_enabled,
          cache_ttl_minutes,
          safe_output_policy,
          locale
        )
        VALUES (1, 0, 1, 0, 1440, 'bounded', 'zh-CN')
        "#,
        [],
    )
    .map_err(|_| AppError::storage("The local settings row could not be initialized."))?;

    Ok(())
}

fn ensure_app_settings_locale_column(conn: &Connection) -> Result<(), AppError> {
    if table_column_exists(conn, "app_settings", "locale")? {
        return Ok(());
    }

    conn.execute(
        "ALTER TABLE app_settings ADD COLUMN locale TEXT NOT NULL DEFAULT 'zh-CN'",
        [],
    )
    .map_err(|_| AppError::storage("The local database schema could not be migrated."))?;

    Ok(())
}

fn table_column_exists(
    conn: &Connection,
    table_name: &str,
    column_name: &str,
) -> Result<bool, AppError> {
    let mut statement = conn
        .prepare(&format!("PRAGMA table_info({table_name})"))
        .map_err(|_| AppError::storage("The local database schema could not be inspected."))?;
    let columns = statement
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|_| AppError::storage("The local database schema could not be inspected."))?;

    for column in columns {
        if column
            .map_err(|_| AppError::storage("The local database schema could not be inspected."))?
            == column_name
        {
            return Ok(true);
        }
    }

    Ok(false)
}

pub fn schema_version(conn: &Connection) -> Result<i64, AppError> {
    conn.query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|_| AppError::storage("The local database schema version could not be read."))
}

pub fn database_file_name() -> String {
    DB_FILE_NAME.to_string()
}

#[cfg(test)]
pub fn test_database_path(name: &str) -> PathBuf {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time should be available")
        .as_nanos();
    std::env::temp_dir()
        .join("mcp-skills-browser-tests")
        .join(format!("{name}-{unique}.sqlite3"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;

    fn table_exists(conn: &Connection, table_name: &str) -> bool {
        conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [table_name],
            |row| row.get::<_, i64>(0),
        )
        .expect("sqlite_master should be readable")
            == 1
    }

    #[test]
    fn migration_repeatably_creates_future_stage_reference_tables() {
        let path = test_database_path("storage-reference-tables");
        let conn = open_database(&path).expect("test database should open");

        migrate(&conn).expect("migration should be repeatable");

        for table_name in [
            "health_checks",
            "version_checks",
            "explanations",
            "activity_jobs",
        ] {
            assert!(table_exists(&conn, table_name), "{table_name} should exist");
        }
    }

    #[test]
    fn migration_adds_locale_to_existing_settings_table() {
        let path = test_database_path("storage-locale-migration");
        let conn = Connection::open(&path).expect("fixture database should open");
        conn.execute_batch(
            r#"
            CREATE TABLE app_settings (
              id INTEGER PRIMARY KEY CHECK (id = 1),
              network_enabled INTEGER NOT NULL DEFAULT 0,
              manual_sync_only INTEGER NOT NULL DEFAULT 1,
              ai_explain_enabled INTEGER NOT NULL DEFAULT 0,
              cache_ttl_minutes INTEGER NOT NULL DEFAULT 1440,
              safe_output_policy TEXT NOT NULL DEFAULT 'bounded',
              created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
              updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
            );
            INSERT INTO app_settings (
              id,
              network_enabled,
              manual_sync_only,
              ai_explain_enabled,
              cache_ttl_minutes,
              safe_output_policy
            )
            VALUES (1, 1, 0, 1, 60, 'redactedOnly');
            PRAGMA user_version = 1;
            "#,
        )
        .expect("old fixture schema should initialize");
        drop(conn);

        let conn = open_database(&path).expect("migration should open old database");
        assert!(
            table_column_exists(&conn, "app_settings", "locale").expect("schema should inspect")
        );
        assert_eq!(
            schema_version(&conn).expect("schema version should read"),
            2
        );
        let locale: String = conn
            .query_row("SELECT locale FROM app_settings WHERE id = 1", [], |row| {
                row.get(0)
            })
            .expect("locale should default onto existing row");

        assert_eq!(locale, "zh-CN");
    }

    #[test]
    fn future_stage_tables_reference_catalog_items() {
        let path = test_database_path("storage-reference-foreign-keys");
        let conn = open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");
        let item_id = catalog_state.items[0].id.as_str();

        conn.execute(
            "INSERT INTO health_checks (id, item_id, status) VALUES (?1, ?2, ?3)",
            ("health-ok", item_id, "ok"),
        )
        .expect("health check should reference catalog item");
        conn.execute(
            "INSERT INTO version_checks (id, item_id, status) VALUES (?1, ?2, ?3)",
            ("version-ok", item_id, "current"),
        )
        .expect("version check should reference catalog item");
        conn.execute(
            "INSERT INTO explanations (id, item_id, provider_ref, summary) VALUES (?1, ?2, ?3, ?4)",
            ("explain-ok", item_id, "provider-ref", "bounded summary"),
        )
        .expect("explanation should reference catalog item");
        conn.execute(
            "INSERT INTO activity_jobs (id, job_type, target_item_id, status) VALUES (?1, ?2, ?3, ?4)",
            ("job-ok", "health_check", item_id, "completed"),
        )
        .expect("activity job should optionally reference catalog item");

        let err = conn
            .execute(
                "INSERT INTO health_checks (id, item_id, status) VALUES (?1, ?2, ?3)",
                ("health-missing", "missing-catalog-item", "ok"),
            )
            .expect_err("future stage rows should reject missing catalog item refs");
        assert!(matches!(
            err,
            rusqlite::Error::SqliteFailure(_, Some(_)) | rusqlite::Error::SqliteFailure(_, None)
        ));
    }
}
