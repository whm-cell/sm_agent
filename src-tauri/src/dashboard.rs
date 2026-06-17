use std::collections::HashSet;

use rusqlite::Connection;

use crate::activity;
use crate::ai_explain;
use crate::catalog::{self, CatalogItemType};
use crate::error::AppError;
use crate::favorites;
use crate::jobs;
use crate::sources::{self, SourceConfigStatus};
use crate::types::{
    DashboardActivityCacheSummary, DashboardCacheSummary, DashboardCatalogCacheSummary,
    DashboardFavoritesCacheSummary, DashboardSourcesCacheSummary, DashboardSummary,
    DashboardUnavailableSummary, NavigationSummary, StageStatus,
};

pub fn load_dashboard_summary(conn: &Connection) -> Result<DashboardSummary, AppError> {
    let sources_state = sources::list_sources(conn)?;
    let catalog_state = catalog::list_catalog(conn)?;
    let favorites_state = favorites::list_favorites(conn)?;
    let activity = activity::list_activity(conn)?;
    let generated_at = now_iso(conn)?;

    Ok(DashboardSummary {
        product_name: "MCP Skills Browser".to_string(),
        stage: "STAGE-05".to_string(),
        requirement_ids: requirement_ids(),
        workstream_ids: workstream_ids(),
        command_groups: command_groups(),
        security_boundaries: security_boundaries(),
        navigation: navigation_summary(),
        cache: DashboardCacheSummary {
            sources: DashboardSourcesCacheSummary {
                total: sources_state.summary.total,
                enabled: sources_state.summary.enabled,
                network_allowed: sources_state.summary.network_allowed,
                local_only: sources_state.summary.local_only,
                configured: sources_state
                    .sources
                    .iter()
                    .filter(|source| source.configuration.status == SourceConfigStatus::Configured)
                    .count(),
                missing: sources_state
                    .sources
                    .iter()
                    .filter(|source| source.configuration.status == SourceConfigStatus::Missing)
                    .count(),
                corrupt: sources_state
                    .sources
                    .iter()
                    .filter(|source| source.configuration.status == SourceConfigStatus::Corrupt)
                    .count(),
            },
            catalog: DashboardCatalogCacheSummary {
                total: catalog_state.summary.total,
                mcp_servers: catalog_state
                    .items
                    .iter()
                    .filter(|item| item.item_type == CatalogItemType::McpServer)
                    .count(),
                agent_skills: catalog_state
                    .items
                    .iter()
                    .filter(|item| item.item_type == CatalogItemType::AgentSkill)
                    .count(),
                metadata_keys: catalog_state
                    .items
                    .iter()
                    .flat_map(|item| item.metadata.keys.iter().cloned())
                    .collect::<HashSet<_>>()
                    .len(),
            },
            favorites: DashboardFavoritesCacheSummary {
                total: favorites_state.summary.total,
                tagged: favorites_state.summary.tagged,
                coverage_percent: favorite_coverage_percent(
                    favorites_state.summary.total,
                    catalog_state.summary.total,
                ),
            },
            activity: DashboardActivityCacheSummary {
                total_loaded: activity.len(),
                latest_event_type: activity.last().map(|event| event.event_type.clone()),
                latest_timestamp: activity.last().map(|event| event.timestamp.clone()),
            },
            health: jobs::dashboard_health_summary(conn)?,
            versions: jobs::dashboard_version_summary(conn)?,
            ai_explanations: ai_explain::dashboard_ai_explanation_summary(conn)?,
            unavailable: unavailable_summary(),
        },
        activity,
        generated_at,
    })
}

fn favorite_coverage_percent(favorites: usize, catalog_total: usize) -> usize {
    if catalog_total == 0 {
        0
    } else {
        ((favorites * 100) / catalog_total).min(100)
    }
}

fn now_iso(conn: &Connection) -> Result<String, AppError> {
    conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |row| {
        row.get(0)
    })
    .map_err(|_| AppError::storage("Current timestamp could not be generated."))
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
        "Dashboard reads local SQLite cache only",
        "No client config auto-write",
        "No default MCP tool or skill script execution",
        "Frontend has no external fetch",
        "Rust commands are typed and enumerated",
        "Health and version checks use cached metadata only in STAGE-04",
        "AI explain material and saved local explanations are metadata-only, redacted, and guarded by explicit provider profile/key source status in STAGE-05",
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
            message: "Local cache summary is available from the read-only command boundary."
                .to_string(),
        },
        NavigationSummary {
            id: "discover".to_string(),
            label: "Discover".to_string(),
            status: StageStatus::Ok,
            message: "Cached source sync, catalog search, details, and favorites are available."
                .to_string(),
        },
        NavigationSummary {
            id: "favorites".to_string(),
            label: "Favorites".to_string(),
            status: StageStatus::Ok,
            message: "Favorites notes, tags, and JSON payload transfer are available locally."
                .to_string(),
        },
        NavigationSummary {
            id: "health".to_string(),
            label: "Health & Versions".to_string(),
            status: StageStatus::ManualOnly,
            message:
                "Local health and version job commands are available without external execution."
                    .to_string(),
        },
        NavigationSummary {
            id: "ai-explain".to_string(),
            label: "AI Explain".to_string(),
            status: StageStatus::ManualOnly,
            message: "Safe AI material preview and provider key source status are available without provider calls.".to_string(),
        },
        NavigationSummary {
            id: "activity".to_string(),
            label: "Activity".to_string(),
            status: StageStatus::Ok,
            message: "Local activity events include health and version job summaries.".to_string(),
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

fn unavailable_summary() -> Vec<DashboardUnavailableSummary> {
    vec![
        DashboardUnavailableSummary {
            id: "ai-explain-provider".to_string(),
            label: "AI provider calls".to_string(),
            status: StageStatus::ManualOnly,
            message: "Provider profiles and local key source status are available; real provider calls still require an explicit later gate."
                .to_string(),
        },
        DashboardUnavailableSummary {
            id: "health".to_string(),
            label: "Health checks".to_string(),
            status: StageStatus::ManualOnly,
            message: "Health checks run from explicit commands using cached metadata only."
                .to_string(),
        },
        DashboardUnavailableSummary {
            id: "version".to_string(),
            label: "Version checks".to_string(),
            status: StageStatus::ManualOnly,
            message: "Version checks use cached metadata and do not fetch release/tag data."
                .to_string(),
        },
    ]
}

fn requirement_ids() -> Vec<String> {
    vec![
        "REQ-002".to_string(),
        "REQ-003".to_string(),
        "REQ-004".to_string(),
        "REQ-005".to_string(),
        "REQ-006".to_string(),
    ]
}

fn workstream_ids() -> Vec<String> {
    vec![
        "WS-02".to_string(),
        "WS-03".to_string(),
        "WS-04".to_string(),
        "WS-05".to_string(),
        "WS-06".to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalog, favorites, storage};

    #[test]
    fn dashboard_summary_reads_local_cache_without_jobs_or_network() {
        let path = storage::test_database_path("dashboard-local-cache");
        let conn = storage::open_database(&path).expect("test database should open");
        let catalog_state = catalog::seed_sample_catalog(&conn).expect("catalog should seed");

        favorites::upsert_favorite(
            &conn,
            favorites::FavoriteUpsertRequest {
                item_id: catalog_state.items[0].id.clone(),
                note: Some("Dashboard visible favorite".to_string()),
                tags: Some(vec!["dashboard".to_string()]),
            },
        )
        .expect("favorite should save");

        let summary = load_dashboard_summary(&conn).expect("dashboard summary should load");

        assert_eq!(summary.stage, "STAGE-05");
        assert_eq!(
            summary.requirement_ids,
            vec!["REQ-002", "REQ-003", "REQ-004", "REQ-005", "REQ-006"]
        );
        assert_eq!(summary.cache.sources.total, 2);
        assert_eq!(summary.cache.catalog.total, 2);
        assert_eq!(summary.cache.catalog.mcp_servers, 1);
        assert_eq!(summary.cache.catalog.agent_skills, 1);
        assert_eq!(summary.cache.favorites.total, 1);
        assert_eq!(summary.cache.favorites.tagged, 1);
        assert_eq!(summary.cache.favorites.coverage_percent, 50);
        assert_eq!(summary.cache.health.total, 0);
        assert_eq!(summary.cache.versions.total, 0);
        assert_eq!(summary.cache.ai_explanations.total, 0);
        assert!(summary.cache.unavailable.iter().any(|item| {
            item.id == "ai-explain-provider" && item.status == StageStatus::ManualOnly
        }));
        assert!(summary
            .cache
            .unavailable
            .iter()
            .filter(|item| item.id == "health" || item.id == "version")
            .all(|item| item.status == StageStatus::ManualOnly));
        assert!(summary
            .security_boundaries
            .iter()
            .any(|boundary| boundary.contains("local SQLite cache")));
        assert!(summary
            .security_boundaries
            .iter()
            .any(|boundary| boundary.contains("AI explain material")));
    }

    #[test]
    fn dashboard_summary_handles_empty_cache() {
        let path = storage::test_database_path("dashboard-empty-cache");
        let conn = storage::open_database(&path).expect("test database should open");

        let summary = load_dashboard_summary(&conn).expect("dashboard summary should load");

        assert_eq!(summary.cache.sources.total, 0);
        assert_eq!(summary.cache.catalog.total, 0);
        assert_eq!(summary.cache.favorites.total, 0);
        assert_eq!(summary.cache.favorites.coverage_percent, 0);
        assert_eq!(summary.cache.activity.total_loaded, 0);
        assert_eq!(summary.cache.ai_explanations.total, 0);
    }
}
