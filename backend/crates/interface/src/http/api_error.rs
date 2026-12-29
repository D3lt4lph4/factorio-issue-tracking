use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::Utc;
use factory_application::configuration_in_force::ConfigurationInForceError;
use serde_json::json;

/// What the user is told when the database holds no configuration yet.
pub const NO_CONFIGURATION_MESSAGE: &str = "There is no configuration yet.";

/// An error answer: a status and a message for the user, without internal text.
#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub error_message: String,
}

/// What a route was doing when it failed, for the log, and what the user is told about it.
pub struct FailedAction {
    /// The method and path, for example `GET /api/floor`.
    pub route: &'static str,
    /// For example `loading the synced work items`.
    pub action: &'static str,
    /// For example `The floor could not be loaded`.
    pub user_message: &'static str,
}

impl ApiError {
    /// Writes the failure and its cause to the server log. The answer holds only the user message and the time to look
    /// up in the log.
    pub fn logged(failed_action: FailedAction, cause: impl std::fmt::Display) -> Self {
        let FailedAction {
            route,
            action,
            user_message,
        }: FailedAction = failed_action;
        tracing::error!("{route}: {action}: {cause}");
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            error_message: format!(
                "{user_message} (see the server log at {} UTC).",
                Utc::now().format("%H:%M:%S")
            ),
        }
    }

    /// The database holds no configuration yet (404), or the one it holds could not be loaded.
    pub fn without_configuration(
        failed_action: FailedAction,
        configuration_in_force_error: ConfigurationInForceError,
    ) -> Self {
        match configuration_in_force_error {
            ConfigurationInForceError::NoneStored => {
                tracing::warn!(
                    "{}: {}: {configuration_in_force_error}",
                    failed_action.route,
                    failed_action.action
                );
                Self {
                    status: StatusCode::NOT_FOUND,
                    error_message: NO_CONFIGURATION_MESSAGE.to_string(),
                }
            }
            ConfigurationInForceError::Repository(_) | ConfigurationInForceError::Faulty(_) => {
                Self::logged(failed_action, configuration_in_force_error)
            }
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(json!({ "error_message": self.error_message })),
        )
            .into_response()
    }
}
