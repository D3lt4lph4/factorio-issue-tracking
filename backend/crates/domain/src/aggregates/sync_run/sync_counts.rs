use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What a succeeded run wrote.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SyncCounts {
    pub work_item_count: u32,
    pub label_change_count: u32,
    pub merge_request_count: u32,
}
