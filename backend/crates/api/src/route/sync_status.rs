use axum::Json;
use axum::extract::State;
use factory_domain::sync_status::SyncStatus;

use crate::api_error::ApiError;
use crate::app_state::AppState;

/// GET /api/sync: the latest sync run and the last succeeded one (either `null` when there is none).
pub async fn sync_status(State(state): State<AppState>) -> Result<Json<SyncStatus>, ApiError> {
    let latest = factory_store::sync_run::latest(&state.database)
        .await
        .map_err(ApiError::internal)?;
    let last_succeeded = factory_store::sync_run::last_succeeded(&state.database)
        .await
        .map_err(ApiError::internal)?;
    Ok(Json(SyncStatus {
        latest,
        last_succeeded,
    }))
}
