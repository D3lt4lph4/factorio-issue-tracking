use crate::configuration_in_force::FaultyConfiguration;
use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use factory_domain::computed::floor_plan::FloorConfiguration;

use crate::api_error::ApiError;
use crate::app_state::AppState;

/// GET /api/floor-configuration: the validated configuration in force, for drawing; 503 when it no longer passes the
/// checks.
pub async fn floor_configuration(
    State(app_state): State<AppState>,
) -> Result<Json<FloorConfiguration>, ApiError> {
    let floor_configuration: Arc<FloorConfiguration> = app_state
        .configuration_in_force
        .current_floor_configuration()
        .map_err(|error: FaultyConfiguration| {
            ApiError::faulty_configuration("GET /api/floor-configuration", &error)
        })?;
    Ok(Json(floor_configuration.as_ref().clone()))
}
