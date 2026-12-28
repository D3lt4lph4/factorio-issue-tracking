use crate::configuration_in_force::FaultyConfiguration;
use factory_postgres::StoreError;
use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use chrono::Utc;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::served_floor::floor_snapshot::{FloorSnapshot, floor_snapshot};
use factory_domain::computed::served_floor::snapshot_period::SnapshotPeriod;
use factory_domain::computed::synced_floor::SyncedFloor;

use crate::api_error::{ApiError, FailedAction};
use crate::app_state::AppState;

/// GET /api/floor: the floor computed from the stored data at the current time, with the configuration in force; 503
/// when that one no longer passes the checks.
pub async fn floor(State(app_state): State<AppState>) -> Result<Json<FloorSnapshot>, ApiError> {
    let floor_configuration: Arc<FloorConfiguration> = app_state
        .configuration_in_force
        .current_floor_configuration()
        .map_err(|error: FaultyConfiguration| {
            ApiError::faulty_configuration("GET /api/floor", &error)
        })?;
    let synced_floor: SyncedFloor = factory_postgres::synced_floor::load(&app_state.database)
        .await
        .map_err(|store_error: StoreError| {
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
        &floor_configuration,
        &synced_floor,
        &SnapshotPeriod {
            now: Utc::now(),
            released_since: None,
        },
    )))
}
