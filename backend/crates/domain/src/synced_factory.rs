use crate::feature::Feature;
use crate::feature_membership::FeatureMembership;
use crate::label_change::LabelChange;
use crate::merge_request::MergeRequest;
use crate::work_item::WorkItem;

/// Everything last synced from GitLab: the work items of the factory and what goes with them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SyncedFactory {
    pub work_items: Vec<WorkItem>,
    pub label_changes: Vec<LabelChange>,
    pub merge_requests: Vec<MergeRequest>,
    pub features: Vec<Feature>,
    pub feature_memberships: Vec<FeatureMembership>,
}
