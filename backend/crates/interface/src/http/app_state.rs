use std::sync::Arc;

use factory_application::performed_sync_run::PerformedSyncRun;
use factory_application::ports::gitlab::gitlab_reader::GitlabReader;
use factory_application::ports::machine::clock::Clock;
use factory_application::ports::machine::pause::Pause;
use factory_application::ports::repositories::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use factory_application::ports::repositories::floor_configuration_repository::FloorConfigurationRepository;

/// What every route can reach.
#[derive(Clone)]
pub struct AppState {
    pub floor_configurations: Arc<dyn FloorConfigurationRepository>,
    pub copy_of_gitlab_repositories: CopyOfGitlabRepositories,
    /// `None` when GITLAB_URL or GITLAB_TOKEN is not set.
    pub gitlab_reader: Option<Arc<dyn GitlabReader>>,
    pub clock: Arc<dyn Clock>,
    pub pause: Arc<dyn Pause>,
    /// The one fact that every request shares and that is not in the database.
    pub performed_sync_run: Arc<PerformedSyncRun>,
}
