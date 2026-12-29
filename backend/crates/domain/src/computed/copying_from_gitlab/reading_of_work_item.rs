use crate::aggregates::feature::Feature;
use crate::aggregates::synced_work_item::label_change::LabelChange;
use crate::aggregates::synced_work_item::merge_request::MergeRequest;
use crate::aggregates::synced_work_item::work_item::WorkItem;

/// A work item together with everything a sync run reads about it. It names its features with what GitLab says of them,
/// where a synced work item keeps only its memberships.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadingOfWorkItem {
    pub work_item: WorkItem,
    pub label_changes: Vec<LabelChange>,
    pub merge_requests: Vec<MergeRequest>,
    pub features: Vec<Feature>,
}
