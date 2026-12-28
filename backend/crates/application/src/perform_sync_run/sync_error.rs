use crate::ports::gitlab_read_error::GitlabReadError;
use crate::ports::repository_error::RepositoryError;

/// Why a sync run failed.
#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error("{0}")]
    GitlabRead(#[from] GitlabReadError),
    #[error("{0}")]
    Repository(#[from] RepositoryError),
}
