use axum::Json;
use axum::extract::State;
use chrono::Utc;
use factory_flow::{FloorInput, FloorSnapshot, floor_snapshot};

use crate::api_error::ApiError;
use crate::app_state::AppState;

/// GET /api/floor: the factory floor computed from the stored data at the current time.
pub async fn floor(State(state): State<AppState>) -> Result<Json<FloorSnapshot>, ApiError> {
    let data = factory_store::floor_data::load(&state.database)
        .await
        .map_err(ApiError::internal)?;
    Ok(Json(floor_snapshot(&FloorInput {
        factory: &state.factory,
        work_items: &data.work_items,
        label_changes: &data.label_changes,
        merge_requests: &data.merge_requests,
        features: &data.features,
        feature_memberships: &data.feature_memberships,
        now: Utc::now(),
        released_since: None,
    })))
}
