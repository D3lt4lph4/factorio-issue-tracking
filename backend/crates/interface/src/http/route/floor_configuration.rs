use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use factory_application::configuration_in_force::FaultyConfiguration;
use factory_application::use_cases::queries::floor_plan::floor_plan;
use factory_domain::computed::floor_plan::FloorPlan;

use crate::http::api_error::ApiError;
use crate::http::app_state::AppState;
use crate::http::body::floor_plan_json::FloorPlanJson;

/// GET /api/floor-configuration: the validated configuration in force, for drawing; 503 when it no longer passes the
/// checks.
pub async fn floor_configuration(
    State(app_state): State<AppState>,
) -> Result<Json<FloorPlanJson>, ApiError> {
    let floor_plan: Arc<FloorPlan> =
        floor_plan(&app_state.configuration_in_force).map_err(|error: FaultyConfiguration| {
            ApiError::faulty_configuration("GET /api/floor-configuration", &error)
        })?;
    Ok(Json(FloorPlanJson::from(floor_plan.as_ref().clone())))
}
