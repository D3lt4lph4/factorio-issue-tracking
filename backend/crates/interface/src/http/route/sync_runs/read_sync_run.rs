use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_application::use_cases::queries;
use factory_domain::aggregates::sync_run::SyncRun;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;
use crate::http::body::sync_status_json::sync_run_json::SyncRunJson;

/// GET /api/sync-runs/{id}: the sync run of this id, as it is now. 404 when no run has it, or when it is no number.
pub async fn read_sync_run(
    State(app_state): State<AppState>,
    sync_run_id_in_address: Result<Path<i64>, PathRejection>,
) -> Result<Json<SyncRunJson>, ApiError> {
    let Path(sync_run_id): Path<i64> = sync_run_id_in_address
        .map_err(|path_rejection: PathRejection| no_such_sync_run(&path_rejection.body_text()))?;
    let sync_run: Option<SyncRun> = queries::sync_run::sync_run(
        app_state.copy_of_gitlab_repositories.sync_runs.as_ref(),
        sync_run_id,
    )
    .await
    .map_err(|repository_error: RepositoryError| {
        ApiError::logged(
            FailedAction {
                route: "GET /api/sync-runs/{id}",
                action: "loading a sync run",
                user_message: "The sync run could not be loaded",
            },
            repository_error,
        )
    })?;
    sync_run
        .map(|sync_run: SyncRun| Json(SyncRunJson::from(sync_run)))
        .ok_or_else(|| no_such_sync_run(&format!("no sync run has the id {sync_run_id}")))
}

fn no_such_sync_run(cause: &str) -> ApiError {
    tracing::warn!("GET /api/sync-runs/{{id}}: loading a sync run: {cause}");
    ApiError {
        status: StatusCode::NOT_FOUND,
        error_message: "There is no such sync run.".to_string(),
    }
}
