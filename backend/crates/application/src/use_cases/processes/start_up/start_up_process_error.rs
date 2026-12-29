use crate::configuration_in_force::FaultyStoredConfiguration;
use crate::ports::repositories::repository_error::RepositoryError;
use crate::use_cases::commands::floor_configuration::import_first_configuration::ImportFirstConfigurationError;

/// Why the start-up stopped; what an earlier step of it saved stays saved.
#[derive(Debug, thiserror::Error)]
pub enum StartUpProcessError {
    #[error("{0}")]
    InterruptedSyncRuns(RepositoryError),
    #[error("{0}")]
    FirstConfiguration(#[from] ImportFirstConfigurationError),
    /// Someone else wrote it, or an earlier version of the program whose checks were weaker: it is repaired in the database.
    #[error("{0}")]
    FaultyStoredConfiguration(#[from] FaultyStoredConfiguration),
    #[error("cannot fill the empty database with sample work items: {0}")]
    SampleWorkItems(RepositoryError),
}
