use serde::Serialize;
use ts_rs::TS;

use crate::http::body::sync_status_json::sync_run_json::SyncRunJson;

/// Why no sync run was started.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct SyncRunRefusal {
    pub error_message: String,
    /// The run already running, when that is why.
    pub running_sync_run: Option<SyncRunJson>,
}
