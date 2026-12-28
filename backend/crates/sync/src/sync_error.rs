use factory_gitlab::GitlabError;
use factory_postgres::StoreError;

/// Why a sync run failed.
#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error("{0}")]
    Gitlab(#[from] GitlabError),
    #[error("{0}")]
    Store(#[from] StoreError),
}
