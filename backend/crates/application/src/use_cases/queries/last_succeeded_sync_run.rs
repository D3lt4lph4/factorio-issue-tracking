use factory_domain::aggregates::sync_run::SyncRun;

use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::sync_run_repository::SyncRunRepository;

/// The sync run that started last among those that succeeded; `None` when no run succeeded.
pub async fn last_succeeded_sync_run(
    sync_runs: &dyn SyncRunRepository,
) -> Result<Option<SyncRun>, RepositoryError> {
    sync_runs.last_succeeded().await
}
