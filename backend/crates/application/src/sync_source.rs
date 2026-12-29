use std::sync::Arc;

use factory_domain::computed::floor_plan::FloorPlan;

use crate::ports::gitlab::gitlab_reader::GitlabReader;

/// What a sync run copies from: GitLab, as the configuration in force at its start says, to its end.
#[derive(Clone)]
pub struct SyncSource {
    pub gitlab_reader: Arc<dyn GitlabReader>,
    pub floor_plan: Arc<FloorPlan>,
}
