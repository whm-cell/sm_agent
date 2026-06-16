use crate::error::AppError;
use crate::types::{
    ActivitySummary, CommandResponse, DashboardSummary, NavigationSummary, StageStatus,
};

const CURRENT_STAGE_TIMESTAMP: &str = "2026-06-16T00:00:00Z";

#[tauri::command]
pub fn dashboard_summary() -> Result<CommandResponse<DashboardSummary>, AppError> {
    Ok(CommandResponse::read_only_mock(DashboardSummary {
        product_name: "MCP Skills Browser".to_string(),
        stage: "STAGE-02".to_string(),
        requirement_ids: vec!["REQ-003".to_string()],
        workstream_ids: vec!["WS-03".to_string()],
        command_groups: command_groups(),
        security_boundaries: security_boundaries(),
        navigation: navigation_summary(),
        activity: vec![ActivitySummary {
            id: "stage-00-dashboard-summary".to_string(),
            event_type: "finished".to_string(),
            message: "Read-only dashboard_summary command returned typed stage data.".to_string(),
            timestamp: CURRENT_STAGE_TIMESTAMP.to_string(),
        }],
        generated_at: CURRENT_STAGE_TIMESTAMP.to_string(),
    }))
}

fn command_groups() -> Vec<String> {
    [
        "sources_*",
        "catalog_*",
        "favorites_*",
        "health_*",
        "version_*",
        "ai_*",
        "dashboard_*",
        "activity_*",
        "settings_*",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn security_boundaries() -> Vec<String> {
    [
        "No client config auto-write",
        "No default MCP tool or skill script execution",
        "Frontend has no external fetch",
        "Rust commands are typed and enumerated",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn navigation_summary() -> Vec<NavigationSummary> {
    vec![
        NavigationSummary {
            id: "dashboard".to_string(),
            label: "Dashboard".to_string(),
            status: StageStatus::Ok,
            message: "Stage-00 summary is available from the read-only command boundary."
                .to_string(),
        },
        NavigationSummary {
            id: "discover".to_string(),
            label: "Discover".to_string(),
            status: StageStatus::ManualOnly,
            message: "Local source sync and cached catalog search are available through typed backend commands."
                .to_string(),
        },
        NavigationSummary {
            id: "favorites".to_string(),
            label: "Favorites".to_string(),
            status: StageStatus::Ok,
            message: "Favorites storage is available through local typed commands.".to_string(),
        },
        NavigationSummary {
            id: "health".to_string(),
            label: "Health & Versions".to_string(),
            status: StageStatus::Unsupported,
            message: "Health and version jobs are not active before STAGE-04.".to_string(),
        },
        NavigationSummary {
            id: "activity".to_string(),
            label: "Activity".to_string(),
            status: StageStatus::ManualOnly,
            message: "Local write activity can be read; JobRunner streaming is still pending."
                .to_string(),
        },
        NavigationSummary {
            id: "settings".to_string(),
            label: "Settings".to_string(),
            status: StageStatus::Ok,
            message: "Local settings are available through the backend command boundary."
                .to_string(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashboard_summary_is_read_only_mock_and_bound_to_ws_03() {
        let response = dashboard_summary().expect("dashboard summary should be available");

        assert!(response.ok);
        assert_eq!(
            response.side_effect,
            crate::types::SideEffectClass::ReadOnlyMock
        );
        assert_eq!(response.data.requirement_ids, vec!["REQ-003"]);
        assert_eq!(response.data.workstream_ids, vec!["WS-03"]);
        assert!(response
            .data
            .security_boundaries
            .iter()
            .any(|boundary| boundary.contains("No client config auto-write")));
        assert_eq!(response.data.command_groups.len(), 9);
        assert_eq!(response.data.navigation.len(), 6);
    }
}
