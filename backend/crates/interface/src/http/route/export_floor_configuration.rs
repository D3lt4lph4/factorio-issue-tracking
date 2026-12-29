use axum::extract::State;
use axum::http::HeaderName;
use axum::http::header::CONTENT_TYPE;
use factory_application::configuration_in_force::ConfigurationInForceError;
use factory_application::use_cases::queries;
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_floor_configuration_document::yaml_document::yaml_of;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;

/// GET /api/floor-configuration/factory.yaml: the configuration in force as YAML text, in the form of `factory.yaml` but
/// without comments, which are not stored.
pub async fn export_floor_configuration(
    State(app_state): State<AppState>,
) -> Result<([(HeaderName, &'static str); 1], String), ApiError> {
    let floor_configuration: FloorConfiguration =
        queries::floor_configuration::floor_configuration(app_state.floor_configurations.as_ref())
            .await
            .map_err(|error: ConfigurationInForceError| {
                ApiError::logged(
                    FailedAction {
                        route: "GET /api/floor-configuration/factory.yaml",
                        action: "loading the configuration in force",
                        user_message: "The configuration could not be exported",
                    },
                    error,
                )
            })?;
    Ok((
        [(CONTENT_TYPE, "application/yaml")],
        yaml_of(&floor_configuration),
    ))
}
