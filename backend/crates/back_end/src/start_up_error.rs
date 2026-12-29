use factory_application::configuration_in_force::FaultyStoredConfiguration;
use factory_application::ports::program_lock::program_lock_error::ProgramLockError;
use factory_application::use_cases::processes::start_up::start_up_process_error::StartUpProcessError;
use factory_gitlab::GitlabError;
use factory_postgres::StoreError;
use factory_postgres::repositories::floor_configuration::repair_of_stored_configuration::RepairOfStoredConfiguration;

use crate::environment::EnvironmentError;

/// Why the back end stopped before or while serving; each message says what it was doing.
#[derive(Debug, thiserror::Error)]
pub enum StartUpError {
    #[error("{0}")]
    Environment(#[from] EnvironmentError),
    #[error("{0}")]
    Database(#[from] StoreError),
    #[error("{0}")]
    ProgramLock(#[from] ProgramLockError),
    #[error("{0}")]
    StartUpProcess(StartUpProcessError),
    #[error("{faulty_stored_configuration}\n{repair_of_stored_configuration}")]
    FaultyStoredConfiguration {
        faulty_stored_configuration: FaultyStoredConfiguration,
        repair_of_stored_configuration: RepairOfStoredConfiguration,
    },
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

impl From<StartUpProcessError> for StartUpError {
    fn from(start_up_process_error: StartUpProcessError) -> Self {
        match start_up_process_error {
            StartUpProcessError::FaultyStoredConfiguration(faulty_stored_configuration) => {
                Self::FaultyStoredConfiguration {
                    repair_of_stored_configuration: RepairOfStoredConfiguration {
                        saved_id: faulty_stored_configuration.saved_id,
                    },
                    faulty_stored_configuration,
                }
            }
            other_error => Self::StartUpProcess(other_error),
        }
    }
}
