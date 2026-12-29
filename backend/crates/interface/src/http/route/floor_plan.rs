use axum::Json;
use axum::extract::State;
use factory_application::configuration_in_force::ConfigurationInForceError;
use factory_application::use_cases::queries;
use factory_domain::computed::floor_plan::FloorPlan;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;
use crate::http::body::floor_plan_json::FloorPlanJson;

/// GET /api/floor-plan: the configuration in force once it has passed the checks, for drawing. 404 when there is none yet.
pub async fn floor_plan(
    State(app_state): State<AppState>,
) -> Result<Json<FloorPlanJson>, ApiError> {
    queries::floor_plan::floor_plan(app_state.floor_configurations.as_ref())
        .await
        .map(|floor_plan: FloorPlan| Json(FloorPlanJson::from(floor_plan)))
        .map_err(|error: ConfigurationInForceError| {
            ApiError::without_configuration(
                FailedAction {
                    route: "GET /api/floor-plan",
                    action: "loading the configuration in force",
                    user_message: "The configuration could not be loaded",
                },
                error,
            )
        })
}
