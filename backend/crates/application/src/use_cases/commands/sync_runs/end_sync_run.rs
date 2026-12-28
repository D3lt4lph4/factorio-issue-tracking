use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;

use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::sync_run_repository::SyncRunRepository;

/// How a sync run ended.
pub enum SyncRunEnd {
    /// With what it saved.
    Succeeded(SyncCounts),
    Failed {
        error_message: String,
    },
}

/// Records how the sync run ended, and returns it ended.
pub async fn end_sync_run(
    sync_runs: &dyn SyncRunRepository,
    sync_run_id: i64,
    sync_run_end: SyncRunEnd,
) -> Result<SyncRun, RepositoryError> {
    match sync_run_end {
        SyncRunEnd::Succeeded(sync_counts) => {
            sync_runs.finish_succeeded(sync_run_id, sync_counts).await
        }
        SyncRunEnd::Failed { error_message } => {
            sync_runs.finish_failed(sync_run_id, &error_message).await
        }
    }
}
