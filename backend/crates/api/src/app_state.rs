use std::sync::Arc;

use factory_application::configuration_in_force::ConfigurationInForce;
use factory_application::ports::clock::Clock;
use factory_application::ports::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use factory_application::ports::floor_configuration_repository::FloorConfigurationRepository;
use factory_application::ports::gitlab_reader::GitlabReader;

/// What every route can reach.
#[derive(Clone)]
pub struct AppState {
    pub configuration_in_force: ConfigurationInForce,
    pub floor_configurations: Arc<dyn FloorConfigurationRepository>,
    pub copy_of_gitlab_repositories: CopyOfGitlabRepositories,
    /// `None` when GITLAB_URL or GITLAB_TOKEN is not set.
    pub gitlab_reader: Option<Arc<dyn GitlabReader>>,
    pub clock: Arc<dyn Clock>,
}
