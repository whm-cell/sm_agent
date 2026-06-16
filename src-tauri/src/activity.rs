use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use serde::Deserialize;
use serde_json::Value;

use crate::error::AppError;
use crate::jobs;
use crate::redaction;
use crate::types::ActivitySummary;

const MAX_ACTIVITY_EVENTS: i64 = 50;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ActivityGetRequest {
    pub job_id: String,
}

pub fn list_activity(conn: &Connection) -> Result<Vec<ActivitySummary>, AppError> {
    let mut stmt = conn
        .prepare(
            r#"
            SELECT id, event_type, safe_message, created_at, metadata_json
            FROM activity_events
            ORDER BY created_at DESC
            LIMIT ?1
            "#,
        )
        .map_err(|_| AppError::storage("Activity events could not be loaded."))?;

    let rows = stmt
        .query_map(params![MAX_ACTIVITY_EVENTS], |row| {
            let metadata_json: String = row.get(4)?;
            Ok(ActivitySummary {
                id: row.get(0)?,
                event_type: row.get(1)?,
                message: row.get(2)?,
                timestamp: row.get(3)?,
                job_id: extract_job_id(&metadata_json),
            })
        })
        .map_err(|_| AppError::storage("Activity events could not be loaded."))?;

    let mut activity = Vec::new();
    for row in rows {
        activity.push(row.map_err(|_| AppError::storage("Activity event could not be read."))?);
    }
    activity.reverse();

    Ok(activity)
}

pub fn get_activity_job(
    conn: &Connection,
    request: ActivityGetRequest,
) -> Result<jobs::JobDetailState, AppError> {
    jobs::get_job_detail(conn, &request.job_id)
}

pub fn record_activity(
    conn: &Connection,
    event_type: &str,
    message: &str,
    metadata: Value,
) -> Result<(), AppError> {
    let safe_message = redaction::redact_for_display(message);
    let safe_metadata = redact_json(metadata);

    conn.execute(
        r#"
        INSERT INTO activity_events (id, event_type, safe_message, metadata_json)
        VALUES (?1, ?2, ?3, ?4)
        "#,
        params![
            generated_activity_id(event_type),
            event_type,
            safe_message,
            safe_metadata.to_string()
        ],
    )
    .map_err(|_| AppError::storage("Activity event could not be recorded."))?;

    Ok(())
}

fn redact_json(value: Value) -> Value {
    match value {
        Value::String(text) => Value::String(redaction::redact_for_display(&text)),
        Value::Array(items) => Value::Array(items.into_iter().map(redact_json).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, value)| (key, redact_json(value)))
                .collect(),
        ),
        other => other,
    }
}

fn extract_job_id(metadata_json: &str) -> Option<String> {
    serde_json::from_str::<Value>(metadata_json)
        .ok()
        .and_then(|value| {
            value
                .get("jobId")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
}

fn generated_activity_id(event_type: &str) -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    format!("activity-{event_type}-{millis}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage;
    use serde_json::json;

    #[test]
    fn activity_redacts_message_and_metadata_before_storage() {
        let path = storage::test_database_path("activity-redaction");
        let conn = storage::open_database(&path).expect("test database should open");

        record_activity(
            &conn,
            "favorite_saved",
            "Saved token=abc123 from /Users/alice/.codex",
            json!({
                "path": "/Users/alice/.codex/skills/demo",
                "url": "https://example.test/catalog.json?api_key=secret"
            }),
        )
        .expect("activity should record");

        let row = conn
            .query_row(
                "SELECT safe_message, metadata_json FROM activity_events LIMIT 1",
                [],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .expect("activity row should be available");

        assert!(!row.0.contains("abc123"));
        assert!(!row.1.contains("secret"));
        assert!(row.0.contains("token=[redacted]"));
        assert!(row.1.contains("api_key=[redacted]"));
    }

    #[test]
    fn activity_list_exposes_safe_job_id_from_metadata() {
        let path = storage::test_database_path("activity-job-id");
        let conn = storage::open_database(&path).expect("test database should open");

        record_activity(
            &conn,
            "health_check_finished",
            "Health check job finished.",
            json!({"jobId": "job-health-123", "path": "/Users/alice/.codex"}),
        )
        .expect("activity should record");

        let activity = list_activity(&conn).expect("activity should load");

        assert_eq!(activity.len(), 1);
        assert_eq!(activity[0].job_id.as_deref(), Some("job-health-123"));
    }
}
