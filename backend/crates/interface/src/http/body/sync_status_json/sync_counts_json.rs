use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use serde::Serialize;
use ts_rs::TS;

/// What a succeeded run wrote.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "SyncCounts")]
pub struct SyncCountsJson {
    pub work_item_count: u32,
    pub label_change_count: u32,
    pub merge_request_count: u32,
}

impl From<SyncCounts> for SyncCountsJson {
    fn from(sync_counts: SyncCounts) -> Self {
        let SyncCounts {
            work_item_count,
            label_change_count,
            merge_request_count,
        }: SyncCounts = sync_counts;
        Self {
            work_item_count,
            label_change_count,
            merge_request_count,
        }
    }
}
