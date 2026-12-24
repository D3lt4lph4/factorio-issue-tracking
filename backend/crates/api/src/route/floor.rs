use axum::Json;
use axum::extract::State;
use chrono::Utc;
use factory_flow::{FloorSnapshot, SnapshotPeriod, floor_snapshot};

use crate::api_error::ApiError;
use crate::app_state::AppState;

/// GET /api/floor: the factory floor computed from the stored data at the current time.
pub async fn floor(State(state): State<AppState>) -> Result<Json<FloorSnapshot>, ApiError> {
    let synced_factory = factory_store::synced_factory::load(&state.database)
        .await
        .map_err(ApiError::internal)?;
    Ok(Json(floor_snapshot(
        &state.factory,
        &synced_factory,
        &SnapshotPeriod {
            now: Utc::now(),
            released_since: None,
        },
    )))
}
