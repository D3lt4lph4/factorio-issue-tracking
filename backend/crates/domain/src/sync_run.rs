use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// One run of the sync from GitLab into the database, with how it ended.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SyncRun {
    #[ts(type = "number")]
    pub id: i64,
    pub state: SyncState,
    #[ts(type = "string")]
    pub started_at: DateTime<Utc>,
    #[ts(type = "string | null")]
    pub finished_at: Option<DateTime<Utc>>,
    /// Set when the run failed.
    pub error_message: Option<String>,
    /// Set when the run succeeded.
    pub counts: Option<SyncCounts>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SyncState {
    Running,
    Succeeded,
    Failed,
}

/// What a succeeded run wrote.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SyncCounts {
    pub work_item_count: u32,
    pub label_change_count: u32,
    pub merge_request_count: u32,
}
