use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::http::header::LOCATION;
use axum::response::{IntoResponse, Response};
use factory_application::configuration_in_force::ConfigurationInForceError;
use factory_application::ports::repositories::sync_run_repository::SyncRunStart;
use factory_application::use_cases::commands::sync_runs::start_sync_run::StartSyncRunError;
use factory_domain::aggregates::sync_run::SyncRun;
use serde::Serialize;
use ts_rs::TS;

use crate::http::api_error::{ApiError, FailedAction, NO_CONFIGURATION_MESSAGE};
use crate::http::app_state::AppState;
use crate::http::body::sync_status_json::sync_run_json::SyncRunJson;
use crate::jobs::sync_task::sync_in_background;

const ROUTE: &str = "POST /api/sync-runs";

/// Why no sync run was started.
#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct SyncRunRefusal {
    pub error_message: String,
    /// The run already running, when that is why.
    pub running_sync_run: Option<SyncRunJson>,
}

pub enum SyncRunNotStarted {
    Refused(SyncRunRefusal),
    Failed(ApiError),
}

/// POST /api/sync-runs: starts a sync run in the background and answers it with its address (201). 409 when one cannot
/// start now: the program is performing one, which is answered with the refusal, GitLab is not configured, or there is no
/// floor configuration yet.
pub async fn start_sync_run(
    State(app_state): State<AppState>,
) -> Result<Response, SyncRunNotStarted> {
    match sync_in_background(&app_state).await {
        Ok(SyncRunStart::Started(sync_run)) => Ok(created(sync_run)),
        Ok(SyncRunStart::AlreadyRunning(sync_run)) => Err(refused(SyncRunRefusal {
            error_message: "A sync run is already running.".to_string(),
            running_sync_run: Some(SyncRunJson::from(sync_run)),
        })),
        Err(refusal @ StartSyncRunError::GitlabNotConfigured) => Err(refused(SyncRunRefusal {
            error_message: refusal.to_string(),
            running_sync_run: None,
        })),
        Err(StartSyncRunError::ConfigurationInForce(ConfigurationInForceError::NoneStored)) => {
            Err(refused(SyncRunRefusal {
                error_message: NO_CONFIGURATION_MESSAGE.to_string(),
                running_sync_run: None,
            }))
        }
        Err(error) => Err(SyncRunNotStarted::Failed(ApiError::logged(
            FailedAction {
                route: ROUTE,
                action: "starting a sync run",
                user_message: "The sync could not be started",
            },
            error,
        ))),
    }
}

fn created(sync_run: SyncRun) -> Response {
    (
        StatusCode::CREATED,
        [(LOCATION, format!("/api/sync-runs/{}", sync_run.id))],
        Json(SyncRunJson::from(sync_run)),
    )
        .into_response()
}

fn refused(sync_run_refusal: SyncRunRefusal) -> SyncRunNotStarted {
    tracing::warn!(
        "{ROUTE}: no sync run started: {}",
        sync_run_refusal.error_message
    );
    SyncRunNotStarted::Refused(sync_run_refusal)
}

impl IntoResponse for SyncRunNotStarted {
    fn into_response(self) -> Response {
        match self {
            Self::Refused(sync_run_refusal) => {
                (StatusCode::CONFLICT, Json(sync_run_refusal)).into_response()
            }
            Self::Failed(api_error) => api_error.into_response(),
        }
    }
}
