use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_application::use_cases::commands::floor_configuration::import_first_configuration::ImportFirstConfigurationError;
use factory_gitlab::GitlabError;
use factory_postgres::StoreError;

use crate::environment::EnvironmentError;

/// Why the back end stopped before or while serving; each message says what it was doing.
#[derive(Debug, thiserror::Error)]
pub enum StartUpError {
    #[error("{0}")]
    Environment(#[from] EnvironmentError),
    #[error("{0}")]
    Configuration(#[from] ImportFirstConfigurationError),
    #[error("{0}")]
    Database(#[from] StoreError),
    #[error("{0}")]
    InterruptedSyncRuns(RepositoryError),
    #[error("cannot fill the empty database with sample work items: {0}")]
    SampleWorkItems(RepositoryError),
    #[error("cannot set up the GitLab client: {0}")]
    GitlabClient(#[from] GitlabError),
    #[error("cannot listen on {address}: {source}")]
    Listen {
        address: &'static str,
        source: std::io::Error,
    },
    #[error("serving the API stopped: {0}")]
    Serve(std::io::Error),
}
