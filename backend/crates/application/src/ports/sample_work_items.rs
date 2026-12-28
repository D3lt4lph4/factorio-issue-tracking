use chrono::{DateTime, Utc};
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_domain::computed::floor_plan::FloorConfiguration;

/// The made-up work items that show the floor without GitLab.
pub trait SampleWorkItems: Send + Sync {
    /// Placed on the steps of this configuration, with a past told back from `now`.
    fn made_up_for(
        &self,
        floor_configuration: &FloorConfiguration,
        now: DateTime<Utc>,
    ) -> Vec<SyncedWorkItem>;
}
