use serde::{Deserialize, Serialize};

use crate::aggregates::feature::FeatureAtSource;
use crate::aggregates::synced_work_item::label_change::LabelChange;
use crate::aggregates::synced_work_item::merge_request::MergeRequest;
use crate::aggregates::synced_work_item::work_item::WorkItem;

/// A work item together with everything the sync reads about it, saved as one unit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncedWorkItem {
    pub work_item: WorkItem,
    pub features: Vec<FeatureAtSource>,
    pub label_changes: Vec<LabelChange>,
    pub merge_requests: Vec<MergeRequest>,
}
