use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use factory_application::ports::repositories::sync_run_repository::SyncRunStart;
use factory_application::use_cases::commands::sync_runs::start_sync_run::StartSyncRunError;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;
use crate::http::body::sync_status_json::sync_run_json::SyncRunJson;
use crate::jobs::sync_task::sync_in_background;

/// POST /api/sync: starts a sync run in the background and returns it (202); when one is already
/// running, returns that one (200) and starts nothing.
pub async fn start_sync(
    State(app_state): State<AppState>,
) -> Result<(StatusCode, Json<SyncRunJson>), ApiError> {
    match sync_in_background(&app_state).await {
        Ok(SyncRunStart::Started(sync_run)) => {
            Ok((StatusCode::ACCEPTED, Json(SyncRunJson::from(sync_run))))
        }
        Ok(SyncRunStart::AlreadyRunning(sync_run)) => {
            Ok((StatusCode::OK, Json(SyncRunJson::from(sync_run))))
        }
        Err(refusal @ StartSyncRunError::GitlabNotConfigured) => {
            tracing::warn!("POST /api/sync: no sync started: {refusal}");
            Err(ApiError {
                status: StatusCode::SERVICE_UNAVAILABLE,
                error_message: refusal.to_string(),
            })
        }
        Err(StartSyncRunError::FaultyConfiguration(error)) => {
            Err(ApiError::faulty_configuration("POST /api/sync", &error))
        }
        Err(StartSyncRunError::Repository(repository_error)) => Err(ApiError::logged(
            FailedAction {
                route: "POST /api/sync",
                action: "starting a sync run",
                user_message: "The sync could not be started",
            },
            repository_error,
        )),
    }
}
