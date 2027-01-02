pub mod sync_counts_json;
pub mod sync_state_json;

use chrono::{DateTime, Utc};
use factory_domain::aggregates::sync_run::SyncRun;
use serde::Serialize;
use ts_rs::TS;

use crate::http::body::sync_run_json::sync_counts_json::SyncCountsJson;
use crate::http::body::sync_run_json::sync_state_json::SyncStateJson;

/// One run of the sync from GitLab into the database, with how it ended.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "SyncRun")]
pub struct SyncRunJson {
    #[ts(type = "number")]
    pub id: i64,
    pub state: SyncStateJson,
    #[ts(type = "string")]
    pub started_at: DateTime<Utc>,
    #[ts(type = "string | null")]
    pub finished_at: Option<DateTime<Utc>>,
    /// Set when the run failed.
    pub error_message: Option<String>,
    /// Set when the run succeeded.
    pub counts: Option<SyncCountsJson>,
}

impl From<SyncRun> for SyncRunJson {
    fn from(sync_run: SyncRun) -> Self {
        let SyncRun {
            id,
            state,
            started_at,
            finished_at,
            error_message,
            counts,
        }: SyncRun = sync_run;
        Self {
            id,
            state: SyncStateJson::from(state),
            started_at,
            finished_at,
            error_message,
            counts: counts.map(SyncCountsJson::from),
        }
    }
}
