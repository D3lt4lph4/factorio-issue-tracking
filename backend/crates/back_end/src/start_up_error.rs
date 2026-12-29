use factory_application::ports::program_lock::program_lock_error::ProgramLockError;
use factory_application::use_cases::processes::start_up::start_up_process_error::StartUpProcessError;
use factory_gitlab::GitlabError;
use factory_postgres::StoreError;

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
    StartUpProcess(#[from] StartUpProcessError),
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
