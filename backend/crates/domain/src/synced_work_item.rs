use serde::{Deserialize, Serialize};

use crate::feature::FeatureAtSource;
use crate::label_change::LabelChange;
use crate::merge_request::MergeRequest;
use crate::work_item::WorkItem;

/// A work item together with everything the sync reads about it, saved as one unit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncedWorkItem {
    pub work_item: WorkItem,
    pub features: Vec<FeatureAtSource>,
    pub label_changes: Vec<LabelChange>,
    pub merge_requests: Vec<MergeRequest>,
}
