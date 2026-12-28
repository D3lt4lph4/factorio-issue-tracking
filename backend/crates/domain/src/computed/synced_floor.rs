use crate::aggregates::feature::Feature;
use crate::aggregates::synced_work_item::feature_membership::FeatureMembership;
use crate::aggregates::synced_work_item::label_change::LabelChange;
use crate::aggregates::synced_work_item::merge_request::MergeRequest;
use crate::aggregates::synced_work_item::work_item::WorkItem;

/// Everything last synced from GitLab: the work items of the floor and what goes with them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SyncedFloor {
    pub work_items: Vec<WorkItem>,
    pub label_changes: Vec<LabelChange>,
    pub merge_requests: Vec<MergeRequest>,
    pub features: Vec<Feature>,
    pub feature_memberships: Vec<FeatureMembership>,
}
