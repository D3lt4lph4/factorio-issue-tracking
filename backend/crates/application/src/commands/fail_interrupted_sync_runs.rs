use crate::ports::repository_error::RepositoryError;
use crate::ports::sync_run_repository::SyncRunRepository;

/// Marks as failed any sync run still noted as running; called at the start of the program, when none is performed yet.
pub async fn fail_interrupted_sync_runs(
    sync_runs: &dyn SyncRunRepository,
) -> Result<(), RepositoryError> {
    sync_runs.fail_interrupted().await
}
