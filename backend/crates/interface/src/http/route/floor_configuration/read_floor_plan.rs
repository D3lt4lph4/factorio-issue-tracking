use axum::Json;
use factory_application::configuration_in_force::ConfigurationInForceError;
use factory_application::use_cases::queries;
use factory_domain::computed::floor_plan::FloorPlan;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;
use crate::http::body::floor_plan_json::FloorPlanJson;

/// GET /api/floor-configuration?only=floor-plan: the configuration in force once it has passed the checks, for drawing.
/// 404 when there is none yet.
pub async fn read_floor_plan(app_state: &AppState) -> Result<Json<FloorPlanJson>, ApiError> {
    queries::floor_plan::floor_plan(app_state.floor_configurations.as_ref())
        .await
        .map(|floor_plan: FloorPlan| Json(FloorPlanJson::from(floor_plan)))
        .map_err(|error: ConfigurationInForceError| {
            ApiError::without_configuration(
                FailedAction {
                    route: "GET /api/floor-configuration?only=floor-plan",
                    action: "loading the configuration in force",
                    user_message: "The configuration could not be loaded",
                },
                error,
            )
        })
}
