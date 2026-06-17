use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SideEffectClass {
    ReadOnlyMock,
    ReadOnly,
    LocalWrite,
    Network,
    ExternalProcess,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CommandResponse<T>
where
    T: Serialize,
{
    pub ok: bool,
    pub data: T,
    pub side_effect: SideEffectClass,
}

impl<T> CommandResponse<T>
where
    T: Serialize,
{
    pub fn read_only_mock(data: T) -> Self {
        Self {
            ok: true,
            data,
            side_effect: SideEffectClass::ReadOnlyMock,
        }
    }

    pub fn read_only(data: T) -> Self {
        Self {
            ok: true,
            data,
            side_effect: SideEffectClass::ReadOnly,
        }
    }

    pub fn local_write(data: T) -> Self {
        Self {
            ok: true,
            data,
            side_effect: SideEffectClass::LocalWrite,
        }
    }

    pub fn network(data: T) -> Self {
        Self {
            ok: true,
            data,
            side_effect: SideEffectClass::Network,
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum StageStatus {
    Ok,
    Unknown,
    ManualOnly,
    Unsupported,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NavigationSummary {
    pub id: String,
    pub label: String,
    pub status: StageStatus,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ActivitySummary {
    pub id: String,
    pub event_type: String,
    pub message: String,
    pub timestamp: String,
    pub job_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSourcesCacheSummary {
    pub total: usize,
    pub enabled: usize,
    pub network_allowed: usize,
    pub local_only: usize,
    pub configured: usize,
    pub missing: usize,
    pub corrupt: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardCatalogCacheSummary {
    pub total: usize,
    pub mcp_servers: usize,
    pub agent_skills: usize,
    pub metadata_keys: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardFavoritesCacheSummary {
    pub total: usize,
    pub tagged: usize,
    pub coverage_percent: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardActivityCacheSummary {
    pub total_loaded: usize,
    pub latest_event_type: Option<String>,
    pub latest_timestamp: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardHealthCacheSummary {
    pub total: usize,
    pub ok: usize,
    pub broken: usize,
    pub auth_required: usize,
    pub unknown: usize,
    pub latest_timestamp: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardVersionCacheSummary {
    pub total: usize,
    pub current: usize,
    pub outdated: usize,
    pub unknown: usize,
    pub latest_timestamp: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardAiExplanationSummary {
    pub total: usize,
    pub low: usize,
    pub medium: usize,
    pub high: usize,
    pub unknown: usize,
    pub latest_timestamp: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardUnavailableSummary {
    pub id: String,
    pub label: String,
    pub status: StageStatus,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardCacheSummary {
    pub sources: DashboardSourcesCacheSummary,
    pub catalog: DashboardCatalogCacheSummary,
    pub favorites: DashboardFavoritesCacheSummary,
    pub activity: DashboardActivityCacheSummary,
    pub health: DashboardHealthCacheSummary,
    pub versions: DashboardVersionCacheSummary,
    pub ai_explanations: DashboardAiExplanationSummary,
    pub unavailable: Vec<DashboardUnavailableSummary>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub product_name: String,
    pub stage: String,
    pub requirement_ids: Vec<String>,
    pub workstream_ids: Vec<String>,
    pub command_groups: Vec<String>,
    pub security_boundaries: Vec<String>,
    pub navigation: Vec<NavigationSummary>,
    pub cache: DashboardCacheSummary,
    pub activity: Vec<ActivitySummary>,
    pub generated_at: String,
}
