use axum::Json;
use axum::extract::State;
use factory_application::use_cases::queries::served_floor::{ServedFloorError, served_floor};
use factory_domain::computed::served_floor::floor_snapshot::FloorSnapshot;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;
use crate::http::body::floor_snapshot_json::FloorSnapshotJson;

/// GET /api/floor: the floor computed from the stored data at the current time, with the configuration in
/// force.
pub async fn floor(State(app_state): State<AppState>) -> Result<Json<FloorSnapshotJson>, ApiError> {
    served_floor(
        app_state.floor_configurations.as_ref(),
        &app_state.copy_of_gitlab_repositories,
        app_state.clock.as_ref(),
    )
    .await
    .map(|floor_snapshot: FloorSnapshot| Json(FloorSnapshotJson::from(floor_snapshot)))
    .map_err(|error: ServedFloorError| match error {
        ServedFloorError::ConfigurationInForce(configuration_in_force_error) => ApiError::logged(
            FailedAction {
                route: "GET /api/floor",
                action: "loading the configuration in force",
                user_message: "The floor could not be loaded",
            },
            configuration_in_force_error,
        ),
        ServedFloorError::Repository(repository_error) => ApiError::logged(
            FailedAction {
                route: "GET /api/floor",
                action: "loading the synced floor",
                user_message: "The floor could not be loaded",
            },
            repository_error,
        ),
    })
}
