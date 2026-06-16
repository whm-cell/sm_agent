use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Error, Serialize)]
#[serde(rename_all = "camelCase")]
#[error("{code}: {message}")]
pub struct AppError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remediation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostic_id: Option<String>,
}

impl AppError {
    #[allow(dead_code)]
    pub fn internal(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            retryable: false,
            remediation: None,
            job_id: None,
            diagnostic_id: Some("stage-00-mock".to_string()),
        }
    }

    pub fn storage(message: impl Into<String>) -> Self {
        Self {
            code: "STORAGE_ERROR".to_string(),
            message: message.into(),
            retryable: false,
            remediation: Some("Reset local settings if the problem persists.".to_string()),
            job_id: None,
            diagnostic_id: Some("stage-01-storage".to_string()),
        }
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self {
            code: "VALIDATION_ERROR".to_string(),
            message: message.into(),
            retryable: true,
            remediation: Some("Review the setting value and try again.".to_string()),
            job_id: None,
            diagnostic_id: None,
        }
    }

    pub fn network(message: impl Into<String>) -> Self {
        Self {
            code: "NETWORK_ERROR".to_string(),
            message: message.into(),
            retryable: true,
            remediation: Some("Check network settings and try again.".to_string()),
            job_id: None,
            diagnostic_id: Some("stage-02-network".to_string()),
        }
    }
}
