use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::aggregates::sync_run::SyncRun;

/// What the page shows about syncing: the latest run (running, failed or succeeded) and the last run that succeeded, which may be an older one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SyncStatus {
    /// `None` when no run started yet.
    pub latest_sync_run: Option<SyncRun>,
    /// `None` when no run succeeded yet.
    pub last_succeeded_sync_run: Option<SyncRun>,
}
