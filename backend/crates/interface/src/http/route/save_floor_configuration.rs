use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use factory_application::configuration_in_force::CheckedConfiguration;
use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_application::use_cases::commands::floor_configuration::save_configuration::{
    ConfigurationNotSaved, SavedSoundConfiguration, save_configuration,
};
use factory_domain::aggregates::floor_configuration::written_floor_configuration::WrittenFloorConfiguration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_domain::computed::floor_plan::FloorPlan;
use factory_floor_configuration_document::json_document::written_in_document;
use serde::Serialize;
use ts_rs::TS;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;

const ROUTE: &str = "PUT /api/floor-configuration/written";

/// Why a configuration was not saved: its faults, each with its place.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct ConfigurationRefusal {
    pub error_message: String,
    /// At least one.
    pub placed_faults: Vec<PlacedFault>,
}

pub enum SaveConfigurationError {
    Refused(ConfigurationRefusal),
    Failed(ApiError),
}

/// PUT /api/floor-configuration/written: checks the configuration as written in the body. With a fault, stores nothing
/// and answers 422 with the faults; otherwise stores it, puts it in force for every request and sync that starts from
/// then on, and answers the validated configuration.
pub async fn save_floor_configuration(
    State(app_state): State<AppState>,
    body: String,
) -> Result<Json<FloorPlan>, SaveConfigurationError> {
    let written_floor_configuration: WrittenFloorConfiguration = written_in_document(&body)
        .map_err(|unexpected_shape: PlacedFault| refused(vec![unexpected_shape]))?;
    let SavedSoundConfiguration {
        saved_floor_configuration,
        floor_configuration,
    }: SavedSoundConfiguration = save_configuration(
        app_state.floor_configurations.as_ref(),
        &written_floor_configuration,
    )
    .await
    .map_err(
        |configuration_not_saved: ConfigurationNotSaved| match configuration_not_saved {
            ConfigurationNotSaved::Faulty(placed_faults) => refused(placed_faults),
            ConfigurationNotSaved::Repository(repository_error) => not_stored(repository_error),
        },
    )?;
    tracing::info!(
        "{ROUTE}: saved the configuration {}, now in force: {} factories, {} lines",
        saved_floor_configuration.id,
        floor_configuration.factories.len(),
        floor_configuration.lines.len()
    );
    app_state
        .configuration_in_force
        .replace_with(CheckedConfiguration::of(saved_floor_configuration));
    Ok(Json(floor_configuration))
}

fn refused(placed_faults: Vec<PlacedFault>) -> SaveConfigurationError {
    for placed_fault in &placed_faults {
        tracing::warn!("{ROUTE}: checking the configuration to save, not saved: {placed_fault}");
    }
    SaveConfigurationError::Refused(ConfigurationRefusal {
        error_message: "The configuration was not saved: it has faults.".to_string(),
        placed_faults,
    })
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
            Self::Failed(api_error) => api_error.into_response(),
        }
    }
}
