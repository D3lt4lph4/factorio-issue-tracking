use axum::Json;
use axum::extract::State;
use factory_domain::sync_run::SyncRun;

use crate::api_error::ApiError;
use crate::app_state::AppState;

/// GET /api/sync: the latest sync run, or `null` when none ran yet.
pub async fn latest_sync(State(state): State<AppState>) -> Result<Json<Option<SyncRun>>, ApiError> {
    factory_store::sync_run::latest(&state.database)
        .await
        .map(Json)
        .map_err(ApiError::internal)
}
