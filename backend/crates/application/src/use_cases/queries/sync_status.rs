use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::computed::copying_from_gitlab::sync_status::SyncStatus;

use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::sync_run_repository::SyncRunRepository;

/// The latest sync run and the last one that succeeded. They are loaded one after the other, and may be of two moments:
/// accepted for a display, by decision (`Decisions` in `model/tla/README.md`).
pub async fn sync_status(sync_runs: &dyn SyncRunRepository) -> Result<SyncStatus, RepositoryError> {
    let latest_sync_run: Option<SyncRun> = sync_runs.latest().await?;
    let last_succeeded_sync_run: Option<SyncRun> = sync_runs.last_succeeded().await?;
    Ok(SyncStatus {
        latest_sync_run,
        last_succeeded_sync_run,
    })
}
