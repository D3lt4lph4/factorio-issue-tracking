use axum::Json;
use axum::extract::State;
use factory_domain::floor_configuration::FloorConfiguration;

use crate::app_state::AppState;

/// GET /api/floor-configuration: the validated configuration.
pub async fn floor_configuration(State(app_state): State<AppState>) -> Json<FloorConfiguration> {
    Json(app_state.floor_configuration.as_ref().clone())
}
