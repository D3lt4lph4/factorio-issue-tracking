use std::sync::Arc;

use crate::ports::repositories::feature_repository::FeatureRepository;
use crate::ports::repositories::last_reading_of_gitlab_repository::LastReadingOfGitlabRepository;
use crate::ports::repositories::sync_run_repository::SyncRunRepository;
use crate::ports::repositories::synced_work_item_repository::SyncedWorkItemRepository;

/// The repositories of what is copied from GitLab and of the runs that copy it. Each of their methods is saved on its own;
/// what must be saved as one goes through a `CopyOfGitlabTransaction`.
#[derive(Clone)]
pub struct CopyOfGitlabRepositories {
    pub synced_work_items: Arc<dyn SyncedWorkItemRepository>,
    pub features: Arc<dyn FeatureRepository>,
    pub last_readings_of_gitlab: Arc<dyn LastReadingOfGitlabRepository>,
    pub sync_runs: Arc<dyn SyncRunRepository>,
}
