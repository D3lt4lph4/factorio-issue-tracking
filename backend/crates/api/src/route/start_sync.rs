use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use factory_domain::sync_run::SyncRun;

use crate::api_error::ApiError;
use crate::app_state::AppState;
use crate::sync_in_background::{run_of, sync_in_background};

/// POST /api/sync: starts a sync run in the background and returns it (202); when one is already
/// running, returns that one (200) and starts nothing.
pub async fn start_sync(
    State(state): State<AppState>,
) -> Result<(StatusCode, Json<SyncRun>), ApiError> {
    let (status, run) = run_of(sync_in_background(&state).await?);
    Ok((status, Json(run)))
}
