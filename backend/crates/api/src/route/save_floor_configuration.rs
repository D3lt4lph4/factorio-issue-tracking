use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use factory_domain::aggregates::floor_configuration::written_floor_configuration::WrittenFloorConfiguration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_domain::computed::checks_of_configuration::validate_floor_configuration::validate_floor_configuration;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_floor_configuration_document::json_document::{document_of, written_in_document};
use factory_postgres::StoreError;
use factory_postgres::floor_configuration::SavedFloorConfiguration;
use serde::Serialize;
use ts_rs::TS;

use crate::api_error::{ApiError, FailedAction};
use crate::app_state::AppState;
use crate::configuration_in_force::CheckedConfiguration;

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
) -> Result<Json<FloorConfiguration>, SaveConfigurationError> {
    let written_floor_configuration: WrittenFloorConfiguration = written_in_document(&body)
        .map_err(|unexpected_shape: PlacedFault| refused(vec![unexpected_shape]))?;
    let floor_configuration: FloorConfiguration =
        validate_floor_configuration(&written_floor_configuration).map_err(refused)?;
    let document: String = document_of(&written_floor_configuration);
    let saved_floor_configuration: SavedFloorConfiguration =
        factory_postgres::floor_configuration::save(&app_state.database, &document)
            .await
            .map_err(not_stored)?;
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

fn not_stored(store_error: StoreError) -> SaveConfigurationError {
    SaveConfigurationError::Failed(ApiError::logged(
        FailedAction {
            route: ROUTE,
            action: "storing the configuration",
            user_message: "The configuration could not be saved",
        },
        store_error,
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
