use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::sync_run_repository::SyncRunRepository;

/// Marks as failed any sync run noted as running. Called only when the program performs none, at its start or when a sync is
/// asked for: such a run was interrupted, and nobody will end it.
pub async fn fail_interrupted_sync_runs(
    sync_runs: &dyn SyncRunRepository,
) -> Result<(), RepositoryError> {
    sync_runs.fail_interrupted().await
}
