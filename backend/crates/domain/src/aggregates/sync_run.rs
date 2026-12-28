pub mod sync_counts;
pub mod sync_state;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::aggregates::sync_run::sync_counts::SyncCounts;
use crate::aggregates::sync_run::sync_state::SyncState;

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
