use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_application::use_cases::commands::floor_configuration::save_configuration::{
    ConfigurationNotSaved, save_configuration,
};
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_floor_configuration_document::json_document::floor_configuration_in_document;
use factory_floor_configuration_document::written_floor_configuration::WrittenFloorConfiguration;
use factory_floor_configuration_document::written_of_floor_configuration::written_of_floor_configuration;

use crate::http::api_error::{ApiError, FailedAction, NO_CONFIGURATION_MESSAGE};
use crate::http::app_state::AppState;
use crate::http::body::placed_fault_json::PlacedFaultJson;
use crate::http::body::refusal::configuration_refusal::ConfigurationRefusal;

const ROUTE: &str = "PUT /api/floor-configuration";

pub enum SaveConfigurationError {
    Refused(ConfigurationRefusal),
    NoConfigurationInForce,
    Failed(ApiError),
}

/// PUT /api/floor-configuration: checks the configuration as written in the body. With a fault, stores nothing
/// and answers 422 with the faults. Without a fault, when there is no configuration yet to replace, stores nothing and
/// answers 409 with the reason. Otherwise stores it, which puts it in force for every request and sync that starts from
/// then on, and answers it as written, in the shape of the body.
pub async fn save_floor_configuration(
    State(app_state): State<AppState>,
    body: String,
) -> Result<Json<WrittenFloorConfiguration>, SaveConfigurationError> {
    let floor_configuration: FloorConfiguration =
        floor_configuration_in_document(&body).map_err(refused)?;
    save_configuration(
        app_state.floor_configurations.as_ref(),
        &floor_configuration,
    )
    .await
    .map_err(
        |configuration_not_saved: ConfigurationNotSaved| match configuration_not_saved {
            ConfigurationNotSaved::Faulty(placed_faults) => refused(placed_faults),
            ConfigurationNotSaved::NoConfigurationInForce => no_configuration_in_force(),
            ConfigurationNotSaved::Repository(repository_error) => not_stored(repository_error),
        },
    )?;
    Ok(Json(written_of_floor_configuration(floor_configuration)))
}

fn refused(placed_faults: Vec<PlacedFault>) -> SaveConfigurationError {
    for placed_fault in &placed_faults {
        tracing::warn!("{ROUTE}: checking the configuration to save, not saved: {placed_fault}");
    }
    SaveConfigurationError::Refused(ConfigurationRefusal {
        error_message: "The configuration was not saved: it has faults.".to_string(),
        placed_faults: placed_faults
            .into_iter()
            .map(PlacedFaultJson::from)
            .collect(),
    })
}

fn no_configuration_in_force() -> SaveConfigurationError {
    tracing::warn!("{ROUTE}: not saved: there is no configuration in force to replace");
    SaveConfigurationError::NoConfigurationInForce
}

fn not_stored(repository_error: RepositoryError) -> SaveConfigurationError {
    SaveConfigurationError::Failed(ApiError::logged(
        FailedAction {
            route: ROUTE,
            action: "storing the configuration",
            user_message: "The configuration could not be saved",
        },
        repository_error,
    ))
}

impl IntoResponse for SaveConfigurationError {
    fn into_response(self) -> Response {
        match self {
            Self::Refused(configuration_refusal) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(configuration_refusal),
            )
                .into_response(),
            Self::NoConfigurationInForce => ApiError {
                status: StatusCode::CONFLICT,
                error_message: NO_CONFIGURATION_MESSAGE.to_string(),
            }
            .into_response(),
            Self::Failed(api_error) => api_error.into_response(),
        }
    }
}
