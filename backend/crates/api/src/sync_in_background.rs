use axum::http::StatusCode;
use factory_domain::sync_run::SyncRun;
use factory_store::sync_run::StartedRun;
use factory_sync::run_sync;

use crate::api_error::ApiError;
use crate::app_state::AppState;

/// Records a run and performs it in the background; returns the run (the running one when one already is).
/// The error says "GitLab is not configured" when GITLAB_URL or GITLAB_TOKEN is not set.
pub async fn sync_in_background(state: &AppState) -> Result<StartedRun, ApiError> {
    let Some(source) = state.gitlab.clone() else {
        return Err(ApiError {
            status: StatusCode::SERVICE_UNAVAILABLE,
            message: "GitLab is not configured: set GITLAB_URL and GITLAB_TOKEN in .env and restart the back end".to_string(),
        });
    };
    let started = factory_store::sync_run::start(&state.database)
        .await
        .map_err(ApiError::internal)?;
    if let StartedRun::Started(run) = &started {
        let database = state.database.clone();
        let run_id = run.id;
        tokio::spawn(async move {
            if let Err(error) = run_sync(source.as_ref(), &database, run_id).await {
                eprintln!("sync run {run_id} could not be recorded: {error}");
            }
        });
    }
    Ok(started)
}

/// The run of a `StartedRun`, whichever it is.
pub fn run_of(started: StartedRun) -> (StatusCode, SyncRun) {
    match started {
        StartedRun::Started(run) => (StatusCode::ACCEPTED, run),
        StartedRun::AlreadyRunning(run) => (StatusCode::OK, run),
    }
}
