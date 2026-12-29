use crate::ports::repositories::repository_error::RepositoryError;
use crate::use_cases::commands::floor_configuration::import_first_configuration::ImportFirstConfigurationError;

/// Why the start-up stopped; what an earlier step of it saved stays saved.
#[derive(Debug, thiserror::Error)]
pub enum StartUpProcessError {
    #[error("{0}")]
    InterruptedSyncRuns(RepositoryError),
    #[error("{0}")]
    Configuration(#[from] ImportFirstConfigurationError),
    #[error("cannot fill the empty database with sample work items: {0}")]
    SampleWorkItems(RepositoryError),
}
