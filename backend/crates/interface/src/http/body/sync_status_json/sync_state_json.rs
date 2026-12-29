use factory_domain::aggregates::sync_run::sync_state::SyncState;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "SyncState")]
pub enum SyncStateJson {
    Running,
    Succeeded,
    Failed,
}

impl From<SyncState> for SyncStateJson {
    fn from(sync_state: SyncState) -> Self {
        match sync_state {
            SyncState::Running => Self::Running,
            SyncState::Succeeded => Self::Succeeded,
            SyncState::Failed => Self::Failed,
        }
    }
}
