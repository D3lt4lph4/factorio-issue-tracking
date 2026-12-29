/// What a succeeded run wrote.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SyncCounts {
    pub work_item_count: u32,
    pub label_change_count: u32,
    pub merge_request_count: u32,
}
