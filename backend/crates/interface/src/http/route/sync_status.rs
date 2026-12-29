use axum::Json;
use axum::extract::State;
use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_application::use_cases::queries;
use factory_domain::computed::copying_from_gitlab::sync_status::SyncStatus;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;
use crate::http::body::sync_status_json::SyncStatusJson;

/// GET /api/sync-status: the latest sync run and the last succeeded one (either `null` when there is none).
pub async fn sync_status(
    State(app_state): State<AppState>,
) -> Result<Json<SyncStatusJson>, ApiError> {
    queries::sync_status::sync_status(app_state.copy_of_gitlab_repositories.sync_runs.as_ref())
        .await
        .map(|sync_status: SyncStatus| Json(SyncStatusJson::from(sync_status)))
        .map_err(|repository_error: RepositoryError| {
            ApiError::logged(
                FailedAction {
                    route: "GET /api/sync-status",
                    action: "loading the sync status",
                    user_message: "The state of the sync could not be loaded",
                },
                repository_error,
            )
        })
}
