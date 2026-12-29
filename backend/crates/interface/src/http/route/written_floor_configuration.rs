use axum::Json;
use axum::extract::State;
use factory_application::configuration_in_force::ConfigurationInForceError;
use factory_application::use_cases::queries::floor_configuration::floor_configuration;
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_floor_configuration_document::written_floor_configuration::WrittenFloorConfiguration;
use factory_floor_configuration_document::written_of_floor_configuration::written_of_floor_configuration;
use serde::Serialize;
use ts_rs::TS;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;

/// The configuration in force as it was written, for editing.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct WrittenConfigurationInForce {
    pub written_floor_configuration: WrittenFloorConfiguration,
}

/// GET /api/floor-configuration/written: the configuration in force as written.
pub async fn written_floor_configuration(
    State(app_state): State<AppState>,
) -> Result<Json<WrittenConfigurationInForce>, ApiError> {
    floor_configuration(app_state.floor_configurations.as_ref())
        .await
        .map(|floor_configuration: FloorConfiguration| {
            Json(WrittenConfigurationInForce {
                written_floor_configuration: written_of_floor_configuration(floor_configuration),
            })
        })
        .map_err(|error: ConfigurationInForceError| {
            ApiError::logged(
                FailedAction {
                    route: "GET /api/floor-configuration/written",
                    action: "loading the configuration in force",
                    user_message: "The configuration could not be loaded",
                },
                error,
            )
        })
}
