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
    pub activity: Vec<ActivitySummary>,
    pub generated_at: String,
}
