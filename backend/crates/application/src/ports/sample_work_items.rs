use chrono::{DateTime, Utc};
use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use factory_domain::computed::floor_plan::FloorPlan;

/// The made-up work items that show the floor without GitLab.
pub trait SampleWorkItems: Send + Sync {
    /// Placed on the steps of this configuration, with a past told back from `now`.
    fn made_up_for(&self, floor_plan: &FloorPlan, now: DateTime<Utc>) -> MadeUpFloor;
}

/// Made-up work items, each once, with every feature they belong to.
#[derive(Debug, Clone, PartialEq)]
pub struct MadeUpFloor {
    pub synced_work_items: Vec<SyncedWorkItem>,
    /// In the order of their cards.
    pub features: Vec<Feature>,
}
