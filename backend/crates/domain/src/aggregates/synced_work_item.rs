pub mod feature_membership;
pub mod iteration;
pub mod label_change;
pub mod merge_request;
pub mod work_item;

use crate::aggregates::synced_work_item::feature_membership::FeatureMembership;
use crate::aggregates::synced_work_item::label_change::LabelChange;
use crate::aggregates::synced_work_item::merge_request::MergeRequest;
use crate::aggregates::synced_work_item::work_item::WorkItem;

/// A work item kept with everything that is only its own. It is loaded and saved as one.
#[derive(Debug, Clone, PartialEq)]
pub struct SyncedWorkItem {
    pub work_item: WorkItem,
    /// None is twice the same.
    pub label_changes: Vec<LabelChange>,
    /// Each as it was when this work item was last read; none twice. Another work item can hold the same one.
    pub merge_requests: Vec<MergeRequest>,
    pub feature_memberships: Vec<FeatureMembership>,
}
