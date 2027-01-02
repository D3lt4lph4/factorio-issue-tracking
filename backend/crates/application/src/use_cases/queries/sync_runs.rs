use factory_domain::aggregates::sync_run::SyncRun;

use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::sync_run_repository::SyncRunRepository;

/// Every sync run ever started, the first one first.
pub async fn sync_runs(sync_runs: &dyn SyncRunRepository) -> Result<Vec<SyncRun>, RepositoryError> {
    sync_runs.all().await
}
