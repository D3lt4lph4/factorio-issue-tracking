use crate::aggregates::synced_work_item::merge_request::MergeRequest;

/// A merge request with the id of the synced work item that holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct MergeRequestOfWorkItem {
    pub work_item_id: i64,
    pub merge_request: MergeRequest,
}
