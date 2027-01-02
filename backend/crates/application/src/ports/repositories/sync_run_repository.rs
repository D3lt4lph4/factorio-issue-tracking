use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use futures::future::BoxFuture;

use crate::ports::repositories::repository_error::RepositoryError;

/// Every sync run ever started.
pub trait SyncRunRepository: Send + Sync {
    /// Records a run as running, unless one already is.
    fn start(&self) -> BoxFuture<'_, Result<SyncRunStart, RepositoryError>>;

    /// A run that is no longer running stays as it is, and is returned so.
    fn finish_succeeded(
        &self,
        sync_run_id: i64,
        sync_counts: SyncCounts,
    ) -> BoxFuture<'_, Result<SyncRun, RepositoryError>>;

    /// A run that is no longer running stays as it is, and is returned so.
    fn finish_failed<'a>(
        &'a self,
        sync_run_id: i64,
        error_message: &'a str,
    ) -> BoxFuture<'a, Result<SyncRun, RepositoryError>>;

    /// Marks as failed the runs noted as running, which nothing performs any more.
    fn fail_interrupted(&self) -> BoxFuture<'_, Result<(), RepositoryError>>;

    /// The first one started first.
    fn all(&self) -> BoxFuture<'_, Result<Vec<SyncRun>, RepositoryError>>;

    /// `None` when no run has this id.
    fn with_id(&self, sync_run_id: i64) -> BoxFuture<'_, Result<Option<SyncRun>, RepositoryError>>;

    /// `None` when no run started yet.
    fn latest(&self) -> BoxFuture<'_, Result<Option<SyncRun>, RepositoryError>>;

    /// `None` when no run succeeded yet.
    fn last_succeeded(&self) -> BoxFuture<'_, Result<Option<SyncRun>, RepositoryError>>;
}

/// What asking for a sync run gave: a run just started, or the one already running, as only one runs at a time.
#[derive(Debug, Clone, PartialEq)]
pub enum SyncRunStart {
    Started(SyncRun),
    AlreadyRunning(SyncRun),
}
