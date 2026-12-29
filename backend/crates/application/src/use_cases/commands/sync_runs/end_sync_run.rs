use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use factory_domain::aggregates::sync_run::sync_state::SyncState;

use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::sync_run_repository::SyncRunRepository;

/// How a sync run ended.
#[derive(Clone)]
pub enum SyncRunEnd {
    /// With what it saved.
    Succeeded(SyncCounts),
    Failed {
        error_message: String,
    },
}

/// Records how the sync run ended, and returns it ended. One that has ended already stays as it is, and is returned so: an
/// earlier try was kept, though its answer was lost, or the run was marked as failed.
pub async fn end_sync_run(
    sync_runs: &dyn SyncRunRepository,
    sync_run_id: i64,
    sync_run_end: SyncRunEnd,
) -> Result<SyncRun, RepositoryError> {
    let (recorded_state, ended_sync_run): (SyncState, SyncRun) = match sync_run_end {
        SyncRunEnd::Succeeded(sync_counts) => (
            SyncState::Succeeded,
            sync_runs.finish_succeeded(sync_run_id, sync_counts).await?,
        ),
        SyncRunEnd::Failed { error_message } => (
            SyncState::Failed,
            sync_runs.finish_failed(sync_run_id, &error_message).await?,
        ),
    };
    if ended_sync_run.state != recorded_state {
        tracing::warn!(
            "sync run {sync_run_id}: recording it as {recorded_state:?} was refused, it had ended as {:?}",
            ended_sync_run.state
        );
    }
    Ok(ended_sync_run)
}
