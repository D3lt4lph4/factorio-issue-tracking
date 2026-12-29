pub mod sync_counts;
pub mod sync_state;

use chrono::{DateTime, Utc};

use crate::aggregates::sync_run::sync_counts::SyncCounts;
use crate::aggregates::sync_run::sync_state::SyncState;

/// One run of the sync from GitLab into the database, with how it ended.
#[derive(Debug, Clone, PartialEq)]
pub struct SyncRun {
    pub id: i64,
    pub state: SyncState,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    /// Set when the run failed.
    pub error_message: Option<String>,
    /// Set when the run succeeded.
    pub counts: Option<SyncCounts>,
}
