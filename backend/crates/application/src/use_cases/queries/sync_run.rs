use factory_domain::aggregates::sync_run::SyncRun;

use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::sync_run_repository::SyncRunRepository;

/// The sync run of this id, as it is now; `None` when no run has it.
pub async fn sync_run(
    sync_runs: &dyn SyncRunRepository,
    sync_run_id: i64,
) -> Result<Option<SyncRun>, RepositoryError> {
    sync_runs.with_id(sync_run_id).await
}
