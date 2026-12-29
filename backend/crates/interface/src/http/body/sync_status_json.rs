//! What the page shows about syncing, and the run it holds.

pub mod sync_counts_json;
pub mod sync_run_json;
pub mod sync_state_json;

use factory_domain::computed::copying_from_gitlab::sync_status::SyncStatus;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::sync_status_json::sync_run_json::SyncRunJson;

/// What the page shows about syncing: the latest run (running, failed or succeeded) and the last run that succeeded, which may be an older one.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "SyncStatus")]
pub struct SyncStatusJson {
    /// `None` when no run started yet.
    pub latest_sync_run: Option<SyncRunJson>,
    /// `None` when no run succeeded yet.
    pub last_succeeded_sync_run: Option<SyncRunJson>,
}

impl From<SyncStatus> for SyncStatusJson {
    fn from(sync_status: SyncStatus) -> Self {
        let SyncStatus {
            latest_sync_run,
            last_succeeded_sync_run,
        }: SyncStatus = sync_status;
        Self {
            latest_sync_run: latest_sync_run.map(SyncRunJson::from),
            last_succeeded_sync_run: last_succeeded_sync_run.map(SyncRunJson::from),
        }
    }
}
