use axum::Json;
use axum::extract::State;
use chrono::Utc;
use factory_flow::{FloorSnapshot, SnapshotPeriod, floor_snapshot};

use crate::api_error::{ApiError, FailedAction};
use crate::app_state::AppState;

/// GET /api/floor: the floor computed from the stored data at the current time.
pub async fn floor(State(app_state): State<AppState>) -> Result<Json<FloorSnapshot>, ApiError> {
    let synced_floor = factory_store::synced_floor::load(&app_state.database)
        .await
        .map_err(|store_error| {
            ApiError::logged(
                FailedAction {
                    route: "GET /api/floor",
                    action: "loading the synced floor",
                    user_message: "The floor could not be loaded",
                },
                store_error,
            )
        })?;
    Ok(Json(floor_snapshot(
        &app_state.floor_configuration,
        &synced_floor,
        &SnapshotPeriod {
            now: Utc::now(),
            released_since: None,
        },
    )))
}
