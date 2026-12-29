use axum::Json;
use axum::extract::State;
use factory_application::configuration_in_force::ConfigurationInForceError;
use factory_application::use_cases::queries::floor_plan::floor_plan;
use factory_domain::computed::floor_plan::FloorPlan;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;
use crate::http::body::floor_plan_json::FloorPlanJson;

/// GET /api/floor-configuration: the validated configuration in force, for drawing.
pub async fn floor_configuration(
    State(app_state): State<AppState>,
) -> Result<Json<FloorPlanJson>, ApiError> {
    floor_plan(app_state.floor_configurations.as_ref())
        .await
        .map(|floor_plan: FloorPlan| Json(FloorPlanJson::from(floor_plan)))
        .map_err(|error: ConfigurationInForceError| {
            ApiError::logged(
                FailedAction {
                    route: "GET /api/floor-configuration",
                    action: "loading the configuration in force",
                    user_message: "The configuration could not be loaded",
                },
                error,
            )
        })
}
