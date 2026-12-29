use std::time::Duration;

use factory_domain::aggregates::sync_run::SyncRun;

use crate::ports::machine::pause::Pause;
use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::sync_run_repository::SyncRunRepository;
use crate::use_cases::commands::sync_runs::end_sync_run::{SyncRunEnd, end_sync_run};

/// One before each new try, longer each time: a database that is only gone for a moment is waited for.
const PAUSES_BETWEEN_TRIES: [Duration; 3] = [
    Duration::from_secs(1),
    Duration::from_secs(5),
    Duration::from_secs(15),
];

/// The run once its end is recorded, at the first try that succeeds. The error of the last try when none does: the run then
/// stays noted as running.
pub(super) async fn recorded_end(
    sync_runs: &dyn SyncRunRepository,
    pause: &dyn Pause,
    sync_run_id: i64,
    sync_run_end: SyncRunEnd,
) -> Result<SyncRun, RepositoryError> {
    for pause_duration in PAUSES_BETWEEN_TRIES {
        match end_sync_run(sync_runs, sync_run_id, sync_run_end.clone()).await {
            Ok(ended_sync_run) => return Ok(ended_sync_run),
            Err(repository_error) => {
                tracing::warn!(
                    "sync run {sync_run_id}: recording its end failed, trying again in {} s: {repository_error}",
                    pause_duration.as_secs()
                );
                pause.wait(pause_duration).await;
            }
        }
    }
    end_sync_run(sync_runs, sync_run_id, sync_run_end).await
}
