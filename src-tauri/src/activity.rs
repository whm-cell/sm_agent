use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use serde_json::Value;

use crate::error::AppError;
use crate::redaction;
use crate::types::ActivitySummary;

const MAX_ACTIVITY_EVENTS: i64 = 50;

pub fn list_activity(conn: &Connection) -> Result<Vec<ActivitySummary>, AppError> {
    let mut stmt = conn
        .prepare(
            r#"
            SELECT id, event_type, safe_message, created_at
            FROM activity_events
            ORDER BY created_at DESC
            LIMIT ?1
            "#,
        )
        .map_err(|_| AppError::storage("Activity events could not be loaded."))?;

    let rows = stmt
        .query_map(params![MAX_ACTIVITY_EVENTS], |row| {
            Ok(ActivitySummary {
                id: row.get(0)?,
                event_type: row.get(1)?,
                message: row.get(2)?,
                timestamp: row.get(3)?,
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
}
