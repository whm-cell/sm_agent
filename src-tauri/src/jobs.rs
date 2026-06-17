use std::collections::HashSet;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::activity;
use crate::catalog::{self, CatalogItemRecord, CatalogItemType};
use crate::error::AppError;
use crate::redaction;
use crate::types::{DashboardHealthCacheSummary, DashboardVersionCacheSummary};

const MAX_JOB_ITEMS: usize = 50;
const MAX_BATCH_CONCURRENCY: usize = 5;
const DEFAULT_HISTORY_LIMIT: usize = 10;
const MAX_HISTORY_LIMIT: usize = 25;
pub const JOB_EVENT_NAME: &str = "mcp-job-event";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum JobType {
    HealthCheck,
    VersionCheck,
    AiExplain,
}

impl JobType {
    fn as_str(&self) -> &'static str {
        match self {
            Self::HealthCheck => "health_check",
            Self::VersionCheck => "version_check",
            Self::AiExplain => "ai_explain",
        }
    }

    pub(crate) fn from_db(value: &str) -> Result<Self, AppError> {
        match value {
            "health_check" => Ok(Self::HealthCheck),
            "version_check" => Ok(Self::VersionCheck),
            "ai_explain" => Ok(Self::AiExplain),
            _ => Err(AppError::storage("A job row has an unknown type.")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum JobStatus {
    Running,
    Succeeded,
    Failed,
    Partial,
    Cancelled,
}

impl JobStatus {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Partial => "partial",
            Self::Cancelled => "cancelled",
        }
    }

    pub(crate) fn from_db(value: &str) -> Result<Self, AppError> {
        match value {
            "running" => Ok(Self::Running),
            "succeeded" => Ok(Self::Succeeded),
            "failed" => Ok(Self::Failed),
            "partial" => Ok(Self::Partial),
            "cancelled" => Ok(Self::Cancelled),
            _ => Err(AppError::storage("A job row has an unknown status.")),
        }
    }

    fn is_finished(&self) -> bool {
        matches!(
            self,
            Self::Succeeded | Self::Failed | Self::Partial | Self::Cancelled
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum JobEventType {
    Started,
    Progress,
    ItemStarted,
    ItemFinished,
    Warning,
    Error,
    Cancelled,
    Finished,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum HealthStatus {
    Ok,
    Broken,
    AuthRequired,
    Unknown,
}

impl HealthStatus {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Broken => "broken",
            Self::AuthRequired => "authRequired",
            Self::Unknown => "unknown",
        }
    }

    pub(crate) fn from_db(value: &str) -> Result<Self, AppError> {
        match value {
            "ok" => Ok(Self::Ok),
            "broken" => Ok(Self::Broken),
            "authRequired" => Ok(Self::AuthRequired),
            "unknown" => Ok(Self::Unknown),
            _ => Err(AppError::storage(
                "A health check row has an unknown status.",
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum VersionStatus {
    Current,
    Outdated,
    Unknown,
}

impl VersionStatus {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Outdated => "outdated",
            Self::Unknown => "unknown",
        }
    }

    pub(crate) fn from_db(value: &str) -> Result<Self, AppError> {
        match value {
            "current" => Ok(Self::Current),
            "outdated" => Ok(Self::Outdated),
            "unknown" => Ok(Self::Unknown),
            _ => Err(AppError::storage(
                "A version check row has an unknown status.",
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobItemRequest {
    pub item_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobItemsRequest {
    pub item_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobCancelRequest {
    pub job_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobHistoryRequest {
    pub item_id: String,
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobRecord {
    pub id: String,
    pub job_type: JobType,
    pub target_item_id: Option<String>,
    pub status: JobStatus,
    pub message: String,
    pub started_at: String,
    pub finished_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobEventRecord {
    pub job_id: String,
    pub event_type: JobEventType,
    pub item_id: Option<String>,
    pub message: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobStreamEvent {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub event: JobEventRecord,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HealthCheckRecord {
    pub id: String,
    pub item_id: String,
    pub status: HealthStatus,
    pub message: String,
    pub checked_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VersionCheckRecord {
    pub id: String,
    pub item_id: String,
    pub status: VersionStatus,
    pub installed_version: String,
    pub latest_version: String,
    pub checked_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobSchedulerSummary {
    pub max_concurrency: usize,
    pub scheduled_batches: usize,
    pub scheduled_items: usize,
    pub parallel_evaluation: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobRunSummary {
    pub total_items: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub unknown: usize,
    pub partial: bool,
    pub scheduler: JobSchedulerSummary,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobRunState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub job: JobRecord,
    pub events: Vec<JobEventRecord>,
    pub health_results: Vec<HealthCheckRecord>,
    pub version_results: Vec<VersionCheckRecord>,
    pub summary: JobRunSummary,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobCancelState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub job: JobRecord,
    pub event: JobEventRecord,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobHistoryState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub item_id: String,
    pub limit: usize,
    pub health_results: Vec<HealthCheckRecord>,
    pub version_results: Vec<VersionCheckRecord>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobTranscriptSummary {
    pub event_count: usize,
    pub persisted_event_count: usize,
    pub streaming: String,
    pub external_execution: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JobDetailState {
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub job: JobRecord,
    pub events: Vec<JobEventRecord>,
    pub health_results: Vec<HealthCheckRecord>,
    pub version_results: Vec<VersionCheckRecord>,
    pub summary: JobRunSummary,
    pub transcript: JobTranscriptSummary,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct JobMetadata {
    events: Option<Vec<JobEventRecord>>,
    event_count: Option<usize>,
    streaming: Option<String>,
    external_execution: Option<bool>,
}

struct RawJobRow {
    id: String,
    job_type: String,
    target_item_id: Option<String>,
    status: String,
    safe_message: String,
    started_at: String,
    finished_at: Option<String>,
}

struct HealthEvaluation {
    status: HealthStatus,
    message: String,
    metadata: Value,
}

struct HealthBatchOutcome {
    item_id: String,
    evaluation: Result<HealthEvaluation, String>,
}

struct VersionEvaluation {
    status: VersionStatus,
    installed_version: String,
    latest_version: String,
    metadata: Value,
}

struct VersionBatchOutcome {
    item_id: String,
    evaluation: Result<VersionEvaluation, String>,
}

#[cfg(test)]
pub fn run_health_check(
    conn: &Connection,
    request: JobItemRequest,
) -> Result<JobRunState, AppError> {
    run_health_checks(
        conn,
        JobItemsRequest {
            item_ids: vec![request.item_id],
        },
    )
}

#[cfg(test)]
pub fn run_health_checks(
    conn: &Connection,
    request: JobItemsRequest,
) -> Result<JobRunState, AppError> {
    run_health_checks_inner(conn, request, "transcriptOnly", &mut |_| {})
}

pub fn run_health_checks_with_events<F>(
    conn: &Connection,
    request: JobItemsRequest,
    mut emit_event: F,
) -> Result<JobRunState, AppError>
where
    F: FnMut(&JobEventRecord),
{
    run_health_checks_inner(conn, request, "tauriEvent", &mut emit_event)
}

fn run_health_checks_inner<F>(
    conn: &Connection,
    request: JobItemsRequest,
    streaming: &str,
    emit_event: &mut F,
) -> Result<JobRunState, AppError>
where
    F: FnMut(&JobEventRecord),
{
    let item_ids = validate_job_item_ids(request.item_ids)?;
    let job_id = generated_id("job-health");
    let started_at = now_iso(conn)?;
    let mut events = vec![event(
        &job_id,
        JobEventType::Started,
        None,
        "Health check job started.",
        &started_at,
    )];
    let _running_job = insert_started_job(
        conn,
        &job_id,
        JobType::HealthCheck,
        target_item_id(&item_ids),
        "Health check job started.",
        &events,
        &started_at,
        streaming,
    )?;
    emit_event(events.last().expect("started event exists"));
    let mut results = Vec::new();
    let mut failed = 0;
    let mut unknown = 0;
    let mut cancelled = false;
    let scheduler = scheduler_summary(item_ids.len());

    for (batch_index, batch) in item_ids.chunks(MAX_BATCH_CONCURRENCY).enumerate() {
        if is_job_cancelled(conn, &job_id)? {
            cancelled = true;
            push_job_event(
                conn,
                &job_id,
                &mut events,
                event(
                    &job_id,
                    JobEventType::Cancelled,
                    batch.first().map(String::as_str),
                    "Job cancelled before scheduling the next batch.",
                    &now_iso(conn)?,
                ),
                streaming,
                emit_event,
            )?;
            break;
        }

        push_job_event(
            conn,
            &job_id,
            &mut events,
            event(
                &job_id,
                JobEventType::Progress,
                None,
                &format!(
                    "Scheduled batch {}/{} with {} item(s); max concurrency {}.",
                    batch_index + 1,
                    scheduler.scheduled_batches,
                    batch.len(),
                    scheduler.max_concurrency
                ),
                &now_iso(conn)?,
            ),
            streaming,
            emit_event,
        )?;

        let mut outcomes: Vec<Option<HealthBatchOutcome>> =
            (0..batch.len()).map(|_| None).collect();
        let mut items_to_evaluate = Vec::new();

        for (position, item_id) in batch.iter().enumerate() {
            if is_job_cancelled(conn, &job_id)? {
                cancelled = true;
                push_job_event(
                    conn,
                    &job_id,
                    &mut events,
                    event(
                        &job_id,
                        JobEventType::Cancelled,
                        Some(item_id),
                        "Job cancelled before processing the next item.",
                        &now_iso(conn)?,
                    ),
                    streaming,
                    emit_event,
                )?;
                break;
            }

            push_job_event(
                conn,
                &job_id,
                &mut events,
                event(
                    &job_id,
                    JobEventType::ItemStarted,
                    Some(item_id),
                    "Checking cached health metadata.",
                    &now_iso(conn)?,
                ),
                streaming,
                emit_event,
            )?;

            match catalog::get_catalog_item(conn, item_id) {
                Ok(item) => items_to_evaluate.push((position, item)),
                Err(err) => {
                    outcomes[position] = Some(HealthBatchOutcome {
                        item_id: item_id.clone(),
                        evaluation: Err(err.message),
                    });
                }
            }
        }

        if cancelled {
            break;
        }

        let mut handles = Vec::new();
        for (position, item) in items_to_evaluate {
            handles.push(thread::spawn(move || {
                let item_id = item.id.clone();
                let evaluation = evaluate_health(&item);
                (position, item_id, evaluation)
            }));
        }

        for handle in handles {
            let (position, item_id, evaluation) = handle
                .join()
                .map_err(|_| AppError::storage("Health batch worker failed."))?;
            outcomes[position] = Some(HealthBatchOutcome {
                item_id,
                evaluation: Ok(evaluation),
            });
        }

        for outcome in outcomes.into_iter().flatten() {
            if is_job_cancelled(conn, &job_id)? {
                cancelled = true;
                push_job_event(
                    conn,
                    &job_id,
                    &mut events,
                    event(
                        &job_id,
                        JobEventType::Cancelled,
                        Some(&outcome.item_id),
                        "Job cancelled before saving the next item result.",
                        &now_iso(conn)?,
                    ),
                    streaming,
                    emit_event,
                )?;
                break;
            }

            match outcome.evaluation {
                Ok(evaluation) => {
                    let checked_at = now_iso(conn)?;
                    if evaluation.status == HealthStatus::Unknown {
                        unknown += 1;
                    }
                    let record = insert_health_result(
                        conn,
                        &job_id,
                        &outcome.item_id,
                        evaluation,
                        &checked_at,
                    )?;
                    push_job_event(
                        conn,
                        &job_id,
                        &mut events,
                        event(
                            &job_id,
                            JobEventType::ItemFinished,
                            Some(&record.item_id),
                            &format!("Health status: {}", record.status.as_str()),
                            &checked_at,
                        ),
                        streaming,
                        emit_event,
                    )?;
                    results.push(record);
                }
                Err(message) => {
                    failed += 1;
                    push_job_event(
                        conn,
                        &job_id,
                        &mut events,
                        event(
                            &job_id,
                            JobEventType::Error,
                            Some(&outcome.item_id),
                            &message,
                            &now_iso(conn)?,
                        ),
                        streaming,
                        emit_event,
                    )?;
                }
            }
        }

        if cancelled {
            break;
        }
    }

    let status = if cancelled {
        JobStatus::Cancelled
    } else {
        finish_status(results.len(), failed)
    };
    let finished_at = now_iso(conn)?;
    if !cancelled {
        push_job_event(
            conn,
            &job_id,
            &mut events,
            event(
                &job_id,
                JobEventType::Finished,
                None,
                "Health check job finished.",
                &finished_at,
            ),
            streaming,
            emit_event,
        )?;
    }

    let final_message = if cancelled {
        "Health check job cancelled."
    } else {
        "Health check job finished."
    };
    let job = finish_job(
        conn,
        &job_id,
        status,
        final_message,
        &events,
        &finished_at,
        streaming,
    )?;
    if !cancelled {
        activity::record_activity(
            conn,
            "health_check_finished",
            "Health check job finished.",
            json!({"jobId": job.id, "totalItems": item_ids.len(), "failed": failed}),
        )?;
    }

    Ok(JobRunState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        summary: JobRunSummary {
            total_items: item_ids.len(),
            succeeded: results.len(),
            failed,
            unknown,
            partial: (failed > 0 && !results.is_empty()) || (cancelled && !results.is_empty()),
            scheduler,
        },
        job,
        events,
        health_results: results,
        version_results: Vec::new(),
    })
}

#[cfg(test)]
pub fn run_version_check(
    conn: &Connection,
    request: JobItemRequest,
) -> Result<JobRunState, AppError> {
    run_version_checks(
        conn,
        JobItemsRequest {
            item_ids: vec![request.item_id],
        },
    )
}

#[cfg(test)]
pub fn run_version_checks(
    conn: &Connection,
    request: JobItemsRequest,
) -> Result<JobRunState, AppError> {
    run_version_checks_inner(conn, request, "transcriptOnly", &mut |_| {})
}

pub fn run_version_checks_with_events<F>(
    conn: &Connection,
    request: JobItemsRequest,
    mut emit_event: F,
) -> Result<JobRunState, AppError>
where
    F: FnMut(&JobEventRecord),
{
    run_version_checks_inner(conn, request, "tauriEvent", &mut emit_event)
}

fn run_version_checks_inner<F>(
    conn: &Connection,
    request: JobItemsRequest,
    streaming: &str,
    emit_event: &mut F,
) -> Result<JobRunState, AppError>
where
    F: FnMut(&JobEventRecord),
{
    let item_ids = validate_job_item_ids(request.item_ids)?;
    let job_id = generated_id("job-version");
    let started_at = now_iso(conn)?;
    let mut events = vec![event(
        &job_id,
        JobEventType::Started,
        None,
        "Version check job started.",
        &started_at,
    )];
    let _running_job = insert_started_job(
        conn,
        &job_id,
        JobType::VersionCheck,
        target_item_id(&item_ids),
        "Version check job started.",
        &events,
        &started_at,
        streaming,
    )?;
    emit_event(events.last().expect("started event exists"));
    let mut results = Vec::new();
    let mut failed = 0;
    let mut unknown = 0;
    let mut cancelled = false;
    let scheduler = scheduler_summary(item_ids.len());

    for (batch_index, batch) in item_ids.chunks(MAX_BATCH_CONCURRENCY).enumerate() {
        if is_job_cancelled(conn, &job_id)? {
            cancelled = true;
            push_job_event(
                conn,
                &job_id,
                &mut events,
                event(
                    &job_id,
                    JobEventType::Cancelled,
                    batch.first().map(String::as_str),
                    "Job cancelled before scheduling the next batch.",
                    &now_iso(conn)?,
                ),
                streaming,
                emit_event,
            )?;
            break;
        }

        push_job_event(
            conn,
            &job_id,
            &mut events,
            event(
                &job_id,
                JobEventType::Progress,
                None,
                &format!(
                    "Scheduled batch {}/{} with {} item(s); max concurrency {}.",
                    batch_index + 1,
                    scheduler.scheduled_batches,
                    batch.len(),
                    scheduler.max_concurrency
                ),
                &now_iso(conn)?,
            ),
            streaming,
            emit_event,
        )?;

        let mut outcomes: Vec<Option<VersionBatchOutcome>> =
            (0..batch.len()).map(|_| None).collect();
        let mut items_to_evaluate = Vec::new();

        for (position, item_id) in batch.iter().enumerate() {
            if is_job_cancelled(conn, &job_id)? {
                cancelled = true;
                push_job_event(
                    conn,
                    &job_id,
                    &mut events,
                    event(
                        &job_id,
                        JobEventType::Cancelled,
                        Some(item_id),
                        "Job cancelled before processing the next item.",
                        &now_iso(conn)?,
                    ),
                    streaming,
                    emit_event,
                )?;
                break;
            }

            push_job_event(
                conn,
                &job_id,
                &mut events,
                event(
                    &job_id,
                    JobEventType::ItemStarted,
                    Some(item_id),
                    "Checking cached version metadata.",
                    &now_iso(conn)?,
                ),
                streaming,
                emit_event,
            )?;

            match catalog::get_catalog_item(conn, item_id) {
                Ok(item) => items_to_evaluate.push((position, item)),
                Err(err) => {
                    outcomes[position] = Some(VersionBatchOutcome {
                        item_id: item_id.clone(),
                        evaluation: Err(err.message),
                    });
                }
            }
        }

        if cancelled {
            break;
        }

        let mut handles = Vec::new();
        for (position, item) in items_to_evaluate {
            handles.push(thread::spawn(move || {
                let item_id = item.id.clone();
                let evaluation = evaluate_version(&item);
                (position, item_id, evaluation)
            }));
        }

        for handle in handles {
            let (position, item_id, evaluation) = handle
                .join()
                .map_err(|_| AppError::storage("Version batch worker failed."))?;
            outcomes[position] = Some(VersionBatchOutcome {
                item_id,
                evaluation: Ok(evaluation),
            });
        }

        for outcome in outcomes.into_iter().flatten() {
            if is_job_cancelled(conn, &job_id)? {
                cancelled = true;
                push_job_event(
                    conn,
                    &job_id,
                    &mut events,
                    event(
                        &job_id,
                        JobEventType::Cancelled,
                        Some(&outcome.item_id),
                        "Job cancelled before saving the next item result.",
                        &now_iso(conn)?,
                    ),
                    streaming,
                    emit_event,
                )?;
                break;
            }

            match outcome.evaluation {
                Ok(evaluation) => {
                    let checked_at = now_iso(conn)?;
                    if evaluation.status == VersionStatus::Unknown {
                        unknown += 1;
                    }
                    let record = insert_version_result(
                        conn,
                        &job_id,
                        &outcome.item_id,
                        evaluation,
                        &checked_at,
                    )?;
                    push_job_event(
                        conn,
                        &job_id,
                        &mut events,
                        event(
                            &job_id,
                            JobEventType::ItemFinished,
                            Some(&record.item_id),
                            &format!("Version status: {}", record.status.as_str()),
                            &checked_at,
                        ),
                        streaming,
                        emit_event,
                    )?;
                    results.push(record);
                }
                Err(message) => {
                    failed += 1;
                    push_job_event(
                        conn,
                        &job_id,
                        &mut events,
                        event(
                            &job_id,
                            JobEventType::Error,
                            Some(&outcome.item_id),
                            &message,
                            &now_iso(conn)?,
                        ),
                        streaming,
                        emit_event,
                    )?;
                }
            }
        }

        if cancelled {
            break;
        }
    }

    let status = if cancelled {
        JobStatus::Cancelled
    } else {
        finish_status(results.len(), failed)
    };
    let finished_at = now_iso(conn)?;
    if !cancelled {
        push_job_event(
            conn,
            &job_id,
            &mut events,
            event(
                &job_id,
                JobEventType::Finished,
                None,
                "Version check job finished.",
                &finished_at,
            ),
            streaming,
            emit_event,
        )?;
    }

    let final_message = if cancelled {
        "Version check job cancelled."
    } else {
        "Version check job finished."
    };
    let job = finish_job(
        conn,
        &job_id,
        status,
        final_message,
        &events,
        &finished_at,
        streaming,
    )?;
    if !cancelled {
        activity::record_activity(
            conn,
            "version_check_finished",
            "Version check job finished.",
            json!({"jobId": job.id, "totalItems": item_ids.len(), "failed": failed}),
        )?;
    }

    Ok(JobRunState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        summary: JobRunSummary {
            total_items: item_ids.len(),
            succeeded: results.len(),
            failed,
            unknown,
            partial: (failed > 0 && !results.is_empty()) || (cancelled && !results.is_empty()),
            scheduler,
        },
        job,
        events,
        health_results: Vec::new(),
        version_results: results,
    })
}

pub fn cancel_job(
    conn: &Connection,
    request: JobCancelRequest,
) -> Result<JobCancelState, AppError> {
    let job_id = validate_job_id(&request.job_id)?;
    let current = get_job(conn, &job_id)?;
    if current.status.is_finished() {
        return Err(AppError::validation("Finished jobs cannot be cancelled."));
    }

    let finished_at = now_iso(conn)?;
    conn.execute(
        r#"
        UPDATE activity_jobs
        SET status = ?1,
            safe_message = ?2,
            finished_at = ?3,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        WHERE id = ?4
        "#,
        params![
            JobStatus::Cancelled.as_str(),
            "Job cancelled.",
            finished_at,
            job_id
        ],
    )
    .map_err(|_| AppError::storage("Job could not be cancelled."))?;

    let job = get_job(conn, &job_id)?;
    let event = event(
        &job_id,
        JobEventType::Cancelled,
        job.target_item_id.as_deref(),
        "Job cancelled.",
        job.finished_at.as_deref().unwrap_or(&finished_at),
    );
    activity::record_activity(
        conn,
        "job_cancelled",
        "Job cancelled.",
        json!({"jobId": job.id}),
    )?;

    Ok(JobCancelState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        job,
        event,
    })
}

pub fn get_job_history(
    conn: &Connection,
    request: JobHistoryRequest,
) -> Result<JobHistoryState, AppError> {
    let item_id = validate_item_id(&request.item_id)?;
    let limit = validate_history_limit(request.limit)?;
    let health_results = get_health_results_for_item(conn, &item_id, limit)?;
    let version_results = get_version_results_for_item(conn, &item_id, limit)?;

    Ok(JobHistoryState {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        item_id,
        limit,
        health_results,
        version_results,
    })
}

pub fn get_job_detail(conn: &Connection, job_id: &str) -> Result<JobDetailState, AppError> {
    let job_id = validate_job_id(job_id)?;
    let job = get_job(conn, &job_id)?;
    let metadata = get_job_metadata(conn, &job_id)?;
    let mut events = metadata.events.unwrap_or_default();
    events.truncate(100);
    let health_results = get_health_results_for_job(conn, &job_id)?;
    let version_results = get_version_results_for_job(conn, &job_id)?;
    let summary = job_detail_summary(&job, &events, &health_results, &version_results);

    Ok(JobDetailState {
        requirement_ids: requirement_ids_for_job_type(&job.job_type),
        workstream_ids: workstream_ids_for_job_type(&job.job_type),
        job,
        transcript: JobTranscriptSummary {
            event_count: metadata.event_count.unwrap_or(events.len()),
            persisted_event_count: events.len(),
            streaming: metadata
                .streaming
                .unwrap_or_else(|| "transcriptOnly".to_string()),
            external_execution: metadata.external_execution.unwrap_or(false),
        },
        events,
        health_results,
        version_results,
        summary,
    })
}

pub fn job_stream_event(event: JobEventRecord) -> JobStreamEvent {
    JobStreamEvent {
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        event,
    }
}

pub fn dashboard_health_summary(
    conn: &Connection,
) -> Result<DashboardHealthCacheSummary, AppError> {
    let mut summary = DashboardHealthCacheSummary {
        total: 0,
        ok: 0,
        broken: 0,
        auth_required: 0,
        unknown: 0,
        latest_timestamp: None,
    };

    let mut stmt = conn
        .prepare(
            r#"
            SELECT status, checked_at
            FROM health_checks
            ORDER BY checked_at ASC
            "#,
        )
        .map_err(|_| AppError::storage("Health check summary could not be loaded."))?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|_| AppError::storage("Health check summary could not be loaded."))?;

    for row in rows {
        let (status, checked_at) =
            row.map_err(|_| AppError::storage("Health check summary row could not be read."))?;
        summary.total += 1;
        match HealthStatus::from_db(&status)? {
            HealthStatus::Ok => summary.ok += 1,
            HealthStatus::Broken => summary.broken += 1,
            HealthStatus::AuthRequired => summary.auth_required += 1,
            HealthStatus::Unknown => summary.unknown += 1,
        }
        summary.latest_timestamp = Some(checked_at);
    }

    Ok(summary)
}

pub fn dashboard_version_summary(
    conn: &Connection,
) -> Result<DashboardVersionCacheSummary, AppError> {
    let mut summary = DashboardVersionCacheSummary {
        total: 0,
        current: 0,
        outdated: 0,
        unknown: 0,
        latest_timestamp: None,
    };

    let mut stmt = conn
        .prepare(
            r#"
            SELECT status, checked_at
            FROM version_checks
            ORDER BY checked_at ASC
            "#,
        )
        .map_err(|_| AppError::storage("Version check summary could not be loaded."))?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|_| AppError::storage("Version check summary could not be loaded."))?;

    for row in rows {
        let (status, checked_at) =
            row.map_err(|_| AppError::storage("Version check summary row could not be read."))?;
        summary.total += 1;
        match VersionStatus::from_db(&status)? {
            VersionStatus::Current => summary.current += 1,
            VersionStatus::Outdated => summary.outdated += 1,
            VersionStatus::Unknown => summary.unknown += 1,
        }
        summary.latest_timestamp = Some(checked_at);
    }

    Ok(summary)
}

fn get_health_results_for_item(
    conn: &Connection,
    item_id: &str,
    limit: usize,
) -> Result<Vec<HealthCheckRecord>, AppError> {
    let mut stmt = conn
        .prepare(
            r#"
            SELECT id, item_id, status, safe_message, checked_at
            FROM health_checks
            WHERE item_id = ?1
            ORDER BY checked_at DESC, created_at DESC
            LIMIT ?2
            "#,
        )
        .map_err(|_| AppError::storage("Health check history could not be loaded."))?;

    let rows = stmt
        .query_map(params![item_id, limit as i64], |row| {
            Ok(RawHealthCheckRecord {
                id: row.get(0)?,
                item_id: row.get(1)?,
                status: row.get(2)?,
                message: row.get(3)?,
                checked_at: row.get(4)?,
            })
        })
        .map_err(|_| AppError::storage("Health check history could not be loaded."))?;

    let mut results = Vec::new();
    for row in rows {
        let raw =
            row.map_err(|_| AppError::storage("Health check history row could not be read."))?;
        results.push(HealthCheckRecord {
            status: HealthStatus::from_db(&raw.status)?,
            id: raw.id,
            item_id: raw.item_id,
            message: redaction::redact_for_display(&raw.message),
            checked_at: raw.checked_at,
        });
    }

    Ok(results)
}

fn get_version_results_for_item(
    conn: &Connection,
    item_id: &str,
    limit: usize,
) -> Result<Vec<VersionCheckRecord>, AppError> {
    let mut stmt = conn
        .prepare(
            r#"
            SELECT id, item_id, status, installed_version, latest_version, checked_at
            FROM version_checks
            WHERE item_id = ?1
            ORDER BY checked_at DESC, created_at DESC
            LIMIT ?2
            "#,
        )
        .map_err(|_| AppError::storage("Version check history could not be loaded."))?;

    let rows = stmt
        .query_map(params![item_id, limit as i64], |row| {
            Ok(RawVersionCheckRecord {
                id: row.get(0)?,
                item_id: row.get(1)?,
                status: row.get(2)?,
                installed_version: row.get(3)?,
                latest_version: row.get(4)?,
                checked_at: row.get(5)?,
            })
        })
        .map_err(|_| AppError::storage("Version check history could not be loaded."))?;

    let mut results = Vec::new();
    for row in rows {
        let raw =
            row.map_err(|_| AppError::storage("Version check history row could not be read."))?;
        results.push(VersionCheckRecord {
            status: VersionStatus::from_db(&raw.status)?,
            id: raw.id,
            item_id: raw.item_id,
            installed_version: redaction::redact_for_display(&raw.installed_version),
            latest_version: redaction::redact_for_display(&raw.latest_version),
            checked_at: raw.checked_at,
        });
    }

    Ok(results)
}

fn get_health_results_for_job(
    conn: &Connection,
    job_id: &str,
) -> Result<Vec<HealthCheckRecord>, AppError> {
    let mut stmt = conn
        .prepare(
            r#"
            SELECT id, item_id, status, safe_message, checked_at
            FROM health_checks
            WHERE json_extract(metadata_json, '$.jobId') = ?1
            ORDER BY checked_at ASC
            "#,
        )
        .map_err(|_| AppError::storage("Health check results could not be loaded."))?;

    let rows = stmt
        .query_map(params![job_id], |row| {
            Ok(RawHealthCheckRecord {
                id: row.get(0)?,
                item_id: row.get(1)?,
                status: row.get(2)?,
                message: row.get(3)?,
                checked_at: row.get(4)?,
            })
        })
        .map_err(|_| AppError::storage("Health check results could not be loaded."))?;

    let mut results = Vec::new();
    for row in rows {
        let raw = row.map_err(|_| AppError::storage("Health check result could not be read."))?;
        results.push(HealthCheckRecord {
            status: HealthStatus::from_db(&raw.status)?,
            id: raw.id,
            item_id: raw.item_id,
            message: raw.message,
            checked_at: raw.checked_at,
        });
    }

    Ok(results)
}

fn get_version_results_for_job(
    conn: &Connection,
    job_id: &str,
) -> Result<Vec<VersionCheckRecord>, AppError> {
    let mut stmt = conn
        .prepare(
            r#"
            SELECT id, item_id, status, installed_version, latest_version, checked_at
            FROM version_checks
            WHERE json_extract(metadata_json, '$.jobId') = ?1
            ORDER BY checked_at ASC
            "#,
        )
        .map_err(|_| AppError::storage("Version check results could not be loaded."))?;

    let rows = stmt
        .query_map(params![job_id], |row| {
            Ok(RawVersionCheckRecord {
                id: row.get(0)?,
                item_id: row.get(1)?,
                status: row.get(2)?,
                installed_version: row.get(3)?,
                latest_version: row.get(4)?,
                checked_at: row.get(5)?,
            })
        })
        .map_err(|_| AppError::storage("Version check results could not be loaded."))?;

    let mut results = Vec::new();
    for row in rows {
        let raw = row.map_err(|_| AppError::storage("Version check result could not be read."))?;
        results.push(VersionCheckRecord {
            status: VersionStatus::from_db(&raw.status)?,
            id: raw.id,
            item_id: raw.item_id,
            installed_version: raw.installed_version,
            latest_version: raw.latest_version,
            checked_at: raw.checked_at,
        });
    }

    Ok(results)
}

#[derive(Debug)]
struct RawHealthCheckRecord {
    id: String,
    item_id: String,
    status: String,
    message: String,
    checked_at: String,
}

#[derive(Debug)]
struct RawVersionCheckRecord {
    id: String,
    item_id: String,
    status: String,
    installed_version: String,
    latest_version: String,
    checked_at: String,
}

#[cfg(test)]
pub fn insert_running_job_for_test(conn: &Connection, id: &str, item_id: &str) {
    conn.execute(
        r#"
        INSERT INTO activity_jobs (id, job_type, target_item_id, status, safe_message)
        VALUES (?1, ?2, ?3, ?4, ?5)
        "#,
        params![
            id,
            JobType::HealthCheck.as_str(),
            item_id,
            "running",
            "Running"
        ],
    )
    .expect("running test job should insert");
}

fn insert_health_result(
    conn: &Connection,
    job_id: &str,
    item_id: &str,
    evaluation: HealthEvaluation,
    checked_at: &str,
) -> Result<HealthCheckRecord, AppError> {
    let id = generated_id("health");
    let message = safe_text(&evaluation.message);
    conn.execute(
        r#"
        INSERT INTO health_checks (id, item_id, status, safe_message, metadata_json, checked_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        "#,
        params![
            id,
            item_id,
            evaluation.status.as_str(),
            message,
            json!({"jobId": job_id, "evaluation": evaluation.metadata}).to_string(),
            checked_at
        ],
    )
    .map_err(|_| AppError::storage("Health check result could not be saved."))?;

    Ok(HealthCheckRecord {
        id,
        item_id: item_id.to_string(),
        status: evaluation.status,
        message,
        checked_at: checked_at.to_string(),
    })
}

fn insert_version_result(
    conn: &Connection,
    job_id: &str,
    item_id: &str,
    evaluation: VersionEvaluation,
    checked_at: &str,
) -> Result<VersionCheckRecord, AppError> {
    let id = generated_id("version");
    conn.execute(
        r#"
        INSERT INTO version_checks (
          id,
          item_id,
          status,
          installed_version,
          latest_version,
          metadata_json,
          checked_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        "#,
        params![
            id,
            item_id,
            evaluation.status.as_str(),
            evaluation.installed_version,
            evaluation.latest_version,
            json!({"jobId": job_id, "evaluation": evaluation.metadata}).to_string(),
            checked_at
        ],
    )
    .map_err(|_| AppError::storage("Version check result could not be saved."))?;

    Ok(VersionCheckRecord {
        id,
        item_id: item_id.to_string(),
        status: evaluation.status,
        installed_version: evaluation.installed_version,
        latest_version: evaluation.latest_version,
        checked_at: checked_at.to_string(),
    })
}

fn insert_started_job(
    conn: &Connection,
    job_id: &str,
    job_type: JobType,
    target_item_id: Option<String>,
    message: &str,
    events: &[JobEventRecord],
    started_at: &str,
    streaming: &str,
) -> Result<JobRecord, AppError> {
    let message = safe_text(message);

    conn.execute(
        r#"
        INSERT INTO activity_jobs (
          id,
          job_type,
          target_item_id,
          status,
          safe_message,
          metadata_json,
          started_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        "#,
        params![
            job_id,
            job_type.as_str(),
            target_item_id,
            JobStatus::Running.as_str(),
            message,
            job_metadata_json(events, streaming),
            started_at
        ],
    )
    .map_err(|_| AppError::storage("Job record could not be started."))?;

    get_job(conn, job_id)
}

fn finish_job(
    conn: &Connection,
    job_id: &str,
    status: JobStatus,
    message: &str,
    events: &[JobEventRecord],
    finished_at: &str,
    streaming: &str,
) -> Result<JobRecord, AppError> {
    conn.execute(
        r#"
        UPDATE activity_jobs
        SET status = ?1,
            safe_message = ?2,
            metadata_json = ?3,
            finished_at = ?4,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        WHERE id = ?5
        "#,
        params![
            status.as_str(),
            safe_text(message),
            job_metadata_json(events, streaming),
            finished_at,
            job_id
        ],
    )
    .map_err(|_| AppError::storage("Job record could not be finished."))?;

    get_job(conn, job_id)
}

fn push_job_event<F>(
    conn: &Connection,
    job_id: &str,
    events: &mut Vec<JobEventRecord>,
    event: JobEventRecord,
    streaming: &str,
    emit_event: &mut F,
) -> Result<(), AppError>
where
    F: FnMut(&JobEventRecord),
{
    events.push(event);
    update_job_metadata(conn, job_id, events, streaming)?;
    emit_event(events.last().expect("pushed event exists"));
    Ok(())
}

fn update_job_metadata(
    conn: &Connection,
    job_id: &str,
    events: &[JobEventRecord],
    streaming: &str,
) -> Result<(), AppError> {
    conn.execute(
        r#"
        UPDATE activity_jobs
        SET metadata_json = ?1,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        WHERE id = ?2
        "#,
        params![job_metadata_json(events, streaming), job_id],
    )
    .map_err(|_| AppError::storage("Job event metadata could not be saved."))?;

    Ok(())
}

fn job_metadata_json(events: &[JobEventRecord], streaming: &str) -> String {
    json!({
        "events": events,
        "eventCount": events.len(),
        "streaming": streaming,
        "externalExecution": false
    })
    .to_string()
}

fn get_job(conn: &Connection, job_id: &str) -> Result<JobRecord, AppError> {
    let row = conn
        .query_row(
            r#"
            SELECT id, job_type, target_item_id, status, safe_message, started_at, finished_at
            FROM activity_jobs
            WHERE id = ?1
            "#,
            params![job_id],
            |row| {
                Ok(RawJobRow {
                    id: row.get(0)?,
                    job_type: row.get(1)?,
                    target_item_id: row.get(2)?,
                    status: row.get(3)?,
                    safe_message: row.get(4)?,
                    started_at: row.get(5)?,
                    finished_at: row.get(6)?,
                })
            },
        )
        .optional()
        .map_err(|_| AppError::storage("Job record could not be loaded."))?
        .ok_or_else(|| AppError::validation("Job was not found."))?;

    Ok(JobRecord {
        id: row.id,
        job_type: JobType::from_db(&row.job_type)?,
        target_item_id: row.target_item_id,
        status: JobStatus::from_db(&row.status)?,
        message: row.safe_message,
        started_at: row.started_at,
        finished_at: row.finished_at,
    })
}

fn is_job_cancelled(conn: &Connection, job_id: &str) -> Result<bool, AppError> {
    let status = conn
        .query_row(
            "SELECT status FROM activity_jobs WHERE id = ?1",
            params![job_id],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|_| AppError::storage("Job status could not be loaded."))?
        .ok_or_else(|| AppError::validation("Job was not found."))?;

    Ok(JobStatus::from_db(&status)? == JobStatus::Cancelled)
}

fn get_job_metadata(conn: &Connection, job_id: &str) -> Result<JobMetadata, AppError> {
    let metadata_json = conn
        .query_row(
            "SELECT metadata_json FROM activity_jobs WHERE id = ?1",
            params![job_id],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|_| AppError::storage("Job metadata could not be loaded."))?
        .ok_or_else(|| AppError::validation("Job was not found."))?;

    serde_json::from_str::<JobMetadata>(&metadata_json)
        .map_err(|_| AppError::storage("Job metadata could not be parsed."))
}

fn evaluate_health(item: &CatalogItemRecord) -> HealthEvaluation {
    let searchable = format!(
        "{} {} {}",
        item.name,
        item.summary,
        item.metadata.capabilities.join(" ")
    )
    .to_ascii_lowercase();

    let (status, message) = if searchable.contains("auth") {
        (
            HealthStatus::AuthRequired,
            "Cached metadata indicates authentication may be required.",
        )
    } else if searchable.contains("broken") || searchable.contains("invalid") {
        (
            HealthStatus::Broken,
            "Cached metadata indicates a broken or invalid entry.",
        )
    } else if item.item_type == CatalogItemType::AgentSkill
        || !item.metadata.capabilities.is_empty()
    {
        (
            HealthStatus::Ok,
            "Cached metadata is present; no external execution was performed.",
        )
    } else {
        (
            HealthStatus::Unknown,
            "Cached metadata is insufficient; no MCP initialize was run.",
        )
    };

    HealthEvaluation {
        status,
        message: message.to_string(),
        metadata: json!({
            "source": "cachedMetadata",
            "itemType": item_type_label(&item.item_type),
            "mcpInitialize": false,
            "skillScriptsExecuted": false
        }),
    }
}

fn evaluate_version(item: &CatalogItemRecord) -> VersionEvaluation {
    let installed = metadata_fact(item, "Version").unwrap_or_default();
    let latest = metadata_fact(item, "Latest release").unwrap_or_default();
    let status = if installed.is_empty() || latest.is_empty() {
        VersionStatus::Unknown
    } else if normalize_version(&installed) == normalize_version(&latest) {
        VersionStatus::Current
    } else {
        VersionStatus::Outdated
    };

    VersionEvaluation {
        status,
        installed_version: installed,
        latest_version: latest,
        metadata: json!({
            "source": "cachedMetadata",
            "externalReleaseFetch": false,
            "tokenUsed": false
        }),
    }
}

fn metadata_fact(item: &CatalogItemRecord, label: &str) -> Option<String> {
    item.metadata
        .provenance
        .iter()
        .find(|fact| fact.label == label)
        .map(|fact| fact.value.clone())
}

fn normalize_version(value: &str) -> String {
    value.trim().trim_start_matches('v').to_ascii_lowercase()
}

fn event(
    job_id: &str,
    event_type: JobEventType,
    item_id: Option<&str>,
    message: &str,
    timestamp: &str,
) -> JobEventRecord {
    JobEventRecord {
        job_id: job_id.to_string(),
        event_type,
        item_id: item_id.map(str::to_string),
        message: safe_text(message),
        timestamp: timestamp.to_string(),
    }
}

fn finish_status(success_count: usize, failed_count: usize) -> JobStatus {
    match (success_count, failed_count) {
        (0, 0) => JobStatus::Failed,
        (0, _) => JobStatus::Failed,
        (_, 0) => JobStatus::Succeeded,
        _ => JobStatus::Partial,
    }
}

fn job_detail_summary(
    job: &JobRecord,
    events: &[JobEventRecord],
    health_results: &[HealthCheckRecord],
    version_results: &[VersionCheckRecord],
) -> JobRunSummary {
    let succeeded = if job.job_type == JobType::AiExplain && job.status == JobStatus::Succeeded {
        1
    } else {
        health_results.len() + version_results.len()
    };
    let failed = events
        .iter()
        .filter(|event| event.event_type == JobEventType::Error)
        .count();
    let unknown = health_results
        .iter()
        .filter(|result| result.status == HealthStatus::Unknown)
        .count()
        + version_results
            .iter()
            .filter(|result| result.status == VersionStatus::Unknown)
            .count();

    let mut item_ids = HashSet::new();
    for event in events {
        if matches!(
            event.event_type,
            JobEventType::ItemStarted | JobEventType::ItemFinished | JobEventType::Error
        ) {
            if let Some(item_id) = &event.item_id {
                item_ids.insert(item_id.clone());
            }
        }
    }
    if let Some(item_id) = &job.target_item_id {
        item_ids.insert(item_id.clone());
    }
    let total_items = if item_ids.is_empty() {
        succeeded + failed
    } else {
        item_ids.len()
    };

    JobRunSummary {
        total_items,
        succeeded,
        failed,
        unknown,
        partial: job.status == JobStatus::Partial || (failed > 0 && succeeded > 0),
        scheduler: scheduler_summary(total_items),
    }
}

fn scheduler_summary(total_items: usize) -> JobSchedulerSummary {
    JobSchedulerSummary {
        max_concurrency: MAX_BATCH_CONCURRENCY,
        scheduled_batches: if total_items == 0 {
            0
        } else {
            total_items.div_ceil(MAX_BATCH_CONCURRENCY)
        },
        scheduled_items: total_items,
        parallel_evaluation: true,
    }
}

fn target_item_id(item_ids: &[String]) -> Option<String> {
    if item_ids.len() == 1 {
        Some(item_ids[0].clone())
    } else {
        None
    }
}

fn validate_job_item_ids(item_ids: Vec<String>) -> Result<Vec<String>, AppError> {
    if item_ids.is_empty() || item_ids.len() > MAX_JOB_ITEMS {
        return Err(AppError::validation("Job item count is invalid."));
    }

    let mut seen = HashSet::new();
    let mut valid = Vec::new();
    for item_id in item_ids {
        let item_id = validate_item_id(&item_id)?;
        if seen.insert(item_id.clone()) {
            valid.push(item_id);
        }
    }

    if valid.is_empty() {
        return Err(AppError::validation("Job item count is invalid."));
    }

    Ok(valid)
}

fn validate_history_limit(limit: Option<usize>) -> Result<usize, AppError> {
    let limit = limit.unwrap_or(DEFAULT_HISTORY_LIMIT);
    if limit == 0 || limit > MAX_HISTORY_LIMIT {
        return Err(AppError::validation("History limit is invalid."));
    }
    Ok(limit)
}

fn validate_item_id(item_id: &str) -> Result<String, AppError> {
    let item_id = item_id.trim();
    if item_id.is_empty()
        || item_id.len() > 120
        || item_id.contains('\0')
        || item_id.contains('/')
        || item_id.contains('\\')
    {
        return Err(AppError::validation("Job item id is invalid."));
    }
    Ok(item_id.to_string())
}

fn validate_job_id(job_id: &str) -> Result<String, AppError> {
    let job_id = job_id.trim();
    if job_id.is_empty()
        || job_id.len() > 160
        || job_id.contains('\0')
        || job_id.contains('/')
        || job_id.contains('\\')
    {
        return Err(AppError::validation("Job id is invalid."));
    }
    Ok(job_id.to_string())
}

fn safe_text(value: &str) -> String {
    redaction::redact_for_display(value)
        .chars()
        .take(180)
        .collect()
}

fn item_type_label(item_type: &CatalogItemType) -> &'static str {
    match item_type {
        CatalogItemType::McpServer => "mcpServer",
        CatalogItemType::AgentSkill => "agentSkill",
    }
}

fn generated_id(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    format!("{prefix}-{nanos}")
}

fn now_iso(conn: &Connection) -> Result<String, AppError> {
    conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |row| {
        row.get(0)
    })
    .map_err(|_| AppError::storage("Current timestamp could not be generated."))
}

fn requirement_ids() -> Vec<String> {
    vec!["REQ-005".to_string()]
}

fn workstream_ids() -> Vec<String> {
    vec!["WS-05".to_string()]
}

fn requirement_ids_for_job_type(job_type: &JobType) -> Vec<String> {
    match job_type {
        JobType::AiExplain => vec!["REQ-006".to_string()],
        JobType::HealthCheck | JobType::VersionCheck => requirement_ids(),
    }
}

fn workstream_ids_for_job_type(job_type: &JobType) -> Vec<String> {
    match job_type {
        JobType::AiExplain => vec!["WS-06".to_string()],
        JobType::HealthCheck | JobType::VersionCheck => workstream_ids(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalog, sources, storage};

    #[test]
    fn health_check_writes_job_result_and_activity() {
        let path = storage::test_database_path("jobs-health-check");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");

        let state = run_health_check(
            &conn,
            JobItemRequest {
                item_id: catalog_state.items[0].id.clone(),
            },
        )
        .expect("health check should run");

        assert_eq!(state.requirement_ids, vec!["REQ-005"]);
        assert_eq!(state.job.job_type, JobType::HealthCheck);
        assert_eq!(state.job.status, JobStatus::Succeeded);
        assert_eq!(state.health_results.len(), 1);
        assert_eq!(state.health_results[0].status, HealthStatus::Ok);
        assert!(state
            .events
            .iter()
            .any(|event| event.event_type == JobEventType::Finished));

        let activity_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM activity_events WHERE event_type = 'health_check_finished'",
                [],
                |row| row.get(0),
            )
            .expect("activity count should load");
        assert_eq!(activity_count, 1);
    }

    #[test]
    fn version_check_uses_cached_metadata_without_external_fetch() {
        let path = storage::test_database_path("jobs-version-check");
        let conn = storage::open_database(&path).expect("test database should open");
        sources::seed_default_sources(&conn).expect("sources should seed");
        catalog::upsert_catalog_item(
            &conn,
            catalog::CatalogItemDraft {
                id: "versioned-skill".to_string(),
                source_id: "local-agent-skills".to_string(),
                name: "Versioned Skill".to_string(),
                item_type: CatalogItemType::AgentSkill,
                summary: "Cached version metadata.".to_string(),
                metadata: json!({
                    "version": "1.0.0",
                    "latestReleaseTag": "1.1.0"
                }),
            },
        )
        .expect("catalog item should save");

        let state = run_version_check(
            &conn,
            JobItemRequest {
                item_id: "versioned-skill".to_string(),
            },
        )
        .expect("version check should run");

        assert_eq!(state.job.status, JobStatus::Succeeded);
        assert_eq!(state.version_results.len(), 1);
        assert_eq!(state.version_results[0].status, VersionStatus::Outdated);
        assert_eq!(state.version_results[0].installed_version, "1.0.0");
        assert_eq!(state.version_results[0].latest_version, "1.1.0");
    }

    #[test]
    fn job_history_lists_latest_local_results_for_item() {
        let path = storage::test_database_path("jobs-history");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");
        let item_id = catalog_state.items[0].id.clone();

        run_health_check(
            &conn,
            JobItemRequest {
                item_id: item_id.clone(),
            },
        )
        .expect("first health check should run");
        run_health_check(
            &conn,
            JobItemRequest {
                item_id: item_id.clone(),
            },
        )
        .expect("second health check should run");
        run_version_check(
            &conn,
            JobItemRequest {
                item_id: item_id.clone(),
            },
        )
        .expect("version check should run");

        let state = get_job_history(
            &conn,
            JobHistoryRequest {
                item_id: item_id.clone(),
                limit: Some(2),
            },
        )
        .expect("history should load");

        assert_eq!(state.requirement_ids, vec!["REQ-005"]);
        assert_eq!(state.workstream_ids, vec!["WS-05"]);
        assert_eq!(state.item_id, item_id);
        assert_eq!(state.limit, 2);
        assert_eq!(state.health_results.len(), 2);
        assert_eq!(state.version_results.len(), 1);
        assert!(state
            .health_results
            .iter()
            .all(|result| result.status == HealthStatus::Ok));
        assert_eq!(state.version_results[0].status, VersionStatus::Unknown);
    }

    #[test]
    fn job_history_validates_item_id_and_limit() {
        let path = storage::test_database_path("jobs-history-validation");
        let conn = storage::open_database(&path).expect("test database should open");

        assert!(get_job_history(
            &conn,
            JobHistoryRequest {
                item_id: "../secret".to_string(),
                limit: Some(10),
            },
        )
        .is_err());
        assert!(get_job_history(
            &conn,
            JobHistoryRequest {
                item_id: "sample-mcp-filesystem".to_string(),
                limit: Some(MAX_HISTORY_LIMIT + 1),
            },
        )
        .is_err());
    }

    #[test]
    fn batch_health_check_records_partial_for_missing_items() {
        let path = storage::test_database_path("jobs-health-partial");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");

        let state = run_health_checks(
            &conn,
            JobItemsRequest {
                item_ids: vec![
                    catalog_state.items[0].id.clone(),
                    "missing-item".to_string(),
                ],
            },
        )
        .expect("batch health check should run");

        assert_eq!(state.job.status, JobStatus::Partial);
        assert_eq!(state.summary.failed, 1);
        assert!(state.summary.partial);
        assert!(state
            .events
            .iter()
            .any(|event| event.event_type == JobEventType::Error));
    }

    #[test]
    fn batch_health_check_uses_bounded_scheduler_windows() {
        let path = storage::test_database_path("jobs-health-bounded-scheduler");
        let conn = storage::open_database(&path).expect("test database should open");
        catalog::seed_sample_catalog(&conn).expect("catalog should seed");

        let mut item_ids = Vec::new();
        for index in 0..7 {
            let id = format!("batch-skill-{index}");
            catalog::upsert_catalog_item(
                &conn,
                catalog::CatalogItemDraft {
                    id: id.clone(),
                    source_id: "local-agent-skills".to_string(),
                    name: format!("Batch Skill {index}"),
                    item_type: CatalogItemType::AgentSkill,
                    summary: "Cached metadata for bounded scheduler test.".to_string(),
                    metadata: json!({
                        "capabilities": ["batch"],
                        "origin": "test"
                    }),
                },
            )
            .expect("catalog item should save");
            item_ids.push(id);
        }

        let state = run_health_checks(&conn, JobItemsRequest { item_ids })
            .expect("batch health check should run");

        assert_eq!(state.health_results.len(), 7);
        assert_eq!(state.summary.scheduler.max_concurrency, 5);
        assert_eq!(state.summary.scheduler.scheduled_batches, 2);
        assert_eq!(state.summary.scheduler.scheduled_items, 7);
        assert!(state.summary.scheduler.parallel_evaluation);
        let progress_events = state
            .events
            .iter()
            .filter(|event| event.event_type == JobEventType::Progress)
            .count();
        assert_eq!(progress_events, 2);
    }

    #[test]
    fn batch_health_check_can_be_cancelled_between_items() {
        let path = storage::test_database_path("jobs-health-running-cancel");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");
        let mut streamed = Vec::new();
        let mut cancelled = false;

        let state = run_health_checks_with_events(
            &conn,
            JobItemsRequest {
                item_ids: vec![
                    catalog_state.items[0].id.clone(),
                    catalog_state.items[1].id.clone(),
                ],
            },
            |event| {
                streamed.push(event.clone());
                if event.event_type == JobEventType::ItemFinished && !cancelled {
                    cancel_job(
                        &conn,
                        JobCancelRequest {
                            job_id: event.job_id.clone(),
                        },
                    )
                    .expect("running job should accept cancellation");
                    cancelled = true;
                }
            },
        )
        .expect("batch health check should return cancelled state");

        assert_eq!(state.job.status, JobStatus::Cancelled);
        assert_eq!(state.health_results.len(), 1);
        assert!(state.summary.partial);
        assert_eq!(state.summary.scheduler.max_concurrency, 5);
        assert!(streamed
            .iter()
            .any(|event| event.event_type == JobEventType::Cancelled));
        let payload = job_stream_event(streamed[0].clone());
        assert_eq!(payload.requirement_ids, vec!["REQ-005"]);
        assert_eq!(payload.workstream_ids, vec!["WS-05"]);
        assert_eq!(payload.event.job_id, state.job.id);

        let detail = get_job_detail(&conn, &state.job.id).expect("job detail should load");
        assert_eq!(detail.job.status, JobStatus::Cancelled);
        assert_eq!(detail.transcript.streaming, "tauriEvent");
        assert_eq!(detail.health_results.len(), 1);
    }

    #[test]
    fn job_item_ids_reject_path_like_values() {
        let path = storage::test_database_path("jobs-invalid-id");
        let conn = storage::open_database(&path).expect("test database should open");

        let err = run_health_check(
            &conn,
            JobItemRequest {
                item_id: "/Users/alice/.codex".to_string(),
            },
        )
        .expect_err("path-like job item ids should be rejected");

        assert_eq!(err.code, "VALIDATION_ERROR");
    }

    #[test]
    fn cancel_running_job_updates_job_and_activity() {
        let path = storage::test_database_path("jobs-cancel");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");
        insert_running_job_for_test(&conn, "running-health-job", &catalog_state.items[0].id);

        let state = cancel_job(
            &conn,
            JobCancelRequest {
                job_id: "running-health-job".to_string(),
            },
        )
        .expect("running job should cancel");

        assert_eq!(state.job.status, JobStatus::Cancelled);
        assert_eq!(state.event.event_type, JobEventType::Cancelled);
    }

    #[test]
    fn job_detail_loads_transcript_results_and_summary() {
        let path = storage::test_database_path("jobs-detail");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");

        let run = run_health_checks(
            &conn,
            JobItemsRequest {
                item_ids: vec![
                    catalog_state.items[0].id.clone(),
                    "missing-item".to_string(),
                ],
            },
        )
        .expect("health check should run");

        let detail = get_job_detail(&conn, &run.job.id).expect("job detail should load");

        assert_eq!(detail.job.id, run.job.id);
        assert_eq!(detail.job.status, JobStatus::Partial);
        assert_eq!(detail.transcript.streaming, "transcriptOnly");
        assert!(!detail.transcript.external_execution);
        assert_eq!(detail.transcript.persisted_event_count, detail.events.len());
        assert_eq!(detail.health_results.len(), 1);
        assert_eq!(detail.summary.total_items, 2);
        assert_eq!(detail.summary.succeeded, 1);
        assert_eq!(detail.summary.failed, 1);
        assert!(detail.summary.partial);
        assert!(detail
            .events
            .iter()
            .any(|event| event.event_type == JobEventType::Error));
    }

    #[test]
    fn job_detail_rejects_path_like_job_id() {
        let path = storage::test_database_path("jobs-detail-invalid-id");
        let conn = storage::open_database(&path).expect("test database should open");

        let err = get_job_detail(&conn, "/Users/alice/.codex")
            .expect_err("path-like job ids should be rejected");

        assert_eq!(err.code, "VALIDATION_ERROR");
    }

    #[test]
    fn dashboard_rollups_count_health_and_version_results() {
        let path = storage::test_database_path("jobs-dashboard-rollup");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");

        run_health_check(
            &conn,
            JobItemRequest {
                item_id: catalog_state.items[0].id.clone(),
            },
        )
        .expect("health check should run");
        run_version_check(
            &conn,
            JobItemRequest {
                item_id: catalog_state.items[1].id.clone(),
            },
        )
        .expect("version check should run");

        let health = dashboard_health_summary(&conn).expect("health rollup should load");
        let versions = dashboard_version_summary(&conn).expect("version rollup should load");

        assert_eq!(health.total, 1);
        assert_eq!(health.ok, 1);
        assert_eq!(versions.total, 1);
        assert_eq!(versions.unknown, 1);
    }
}
