use factory_floor_configuration_document::json_document::StoredDocumentError;
use std::sync::Arc;

use axum::extract::State;
use axum::http::HeaderName;
use axum::http::header::CONTENT_TYPE;
use factory_application::configuration_in_force::CheckedConfiguration;
use factory_application::use_cases::queries::floor_configuration::floor_configuration;
use factory_floor_configuration_document::json_document::yaml_of_document;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;

/// GET /api/floor-configuration/factory.yaml: the configuration in force as YAML text, in the form of `factory.yaml` but
/// without comments, which the stored document cannot keep. Answered even when the configuration has faults.
pub async fn export_floor_configuration(
    State(app_state): State<AppState>,
) -> Result<([(HeaderName, &'static str); 1], String), ApiError> {
    let checked_configuration: Arc<CheckedConfiguration> =
        floor_configuration(&app_state.configuration_in_force);
    let yaml_text: String = yaml_of_document(
        &checked_configuration.saved_floor_configuration.document,
    )
    .map_err(|error: StoredDocumentError| {
        ApiError::logged(
            FailedAction {
                route: "GET /api/floor-configuration/factory.yaml",
                action: "writing the configuration in force as YAML",
                user_message: "The configuration could not be exported",
            },
            error,
        )
    })?;
    Ok(([(CONTENT_TYPE, "application/yaml")], yaml_text))
}
