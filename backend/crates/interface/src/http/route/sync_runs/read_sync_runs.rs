use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_application::use_cases::queries;
use factory_domain::aggregates::sync_run::SyncRun;

use crate::http::api_error::{ApiError, FailedAction};
use crate::http::app_state::AppState;
use crate::http::body::sync_run_json::SyncRunJson;
use crate::http::route::sync_runs::selection_of_sync_runs::SelectionOfSyncRuns;
use crate::http::selection_in_address::{SelectionInAddress, asked_selection};

const ROUTE: &str = "GET /api/sync-runs";

/// GET /api/sync-runs: every sync run ever started, the first one first. With `?only=latest-sync-run` or
/// `?only=last-succeeded-sync-run`, that run alone, or `null` when there is none. 400 for any other `only`.
pub async fn read_sync_runs(
    State(app_state): State<AppState>,
    selection_in_address: Result<Query<SelectionInAddress<SelectionOfSyncRuns>>, QueryRejection>,
) -> Result<Response, ApiError> {
    match asked_selection(ROUTE, selection_in_address)? {
        None => every_sync_run(&app_state).await,
        Some(SelectionOfSyncRuns::LatestSyncRun) => latest_sync_run(&app_state).await,
        Some(SelectionOfSyncRuns::LastSucceededSyncRun) => {
            last_succeeded_sync_run(&app_state).await
        }
    }
}

async fn every_sync_run(app_state: &AppState) -> Result<Response, ApiError> {
    let sync_runs: Vec<SyncRun> =
        queries::sync_runs::sync_runs(app_state.copy_of_gitlab_repositories.sync_runs.as_ref())
            .await
            .map_err(|repository_error: RepositoryError| {
                ApiError::logged(
                    FailedAction {
                        route: ROUTE,
                        action: "loading the sync runs",
                        user_message: "The sync runs could not be loaded",
                    },
                    repository_error,
                )
            })?;
    let sync_runs_json: Vec<SyncRunJson> = sync_runs.into_iter().map(SyncRunJson::from).collect();
    Ok(Json(sync_runs_json).into_response())
}

async fn latest_sync_run(app_state: &AppState) -> Result<Response, ApiError> {
    let latest_sync_run: Option<SyncRun> = queries::latest_sync_run::latest_sync_run(
        app_state.copy_of_gitlab_repositories.sync_runs.as_ref(),
    )
    .await
    .map_err(|repository_error: RepositoryError| {
        ApiError::logged(
            FailedAction {
                route: "GET /api/sync-runs?only=latest-sync-run",
                action: "loading the latest sync run",
                user_message: "The latest sync run could not be loaded",
            },
            repository_error,
        )
    })?;
    Ok(one_or_null(latest_sync_run))
}

async fn last_succeeded_sync_run(app_state: &AppState) -> Result<Response, ApiError> {
    let last_succeeded_sync_run: Option<SyncRun> =
        queries::last_succeeded_sync_run::last_succeeded_sync_run(
            app_state.copy_of_gitlab_repositories.sync_runs.as_ref(),
        )
        .await
        .map_err(|repository_error: RepositoryError| {
            ApiError::logged(
                FailedAction {
                    route: "GET /api/sync-runs?only=last-succeeded-sync-run",
                    action: "loading the last succeeded sync run",
                    user_message: "The last succeeded sync run could not be loaded",
                },
                repository_error,
            )
        })?;
    Ok(one_or_null(last_succeeded_sync_run))
}

fn one_or_null(sync_run: Option<SyncRun>) -> Response {
    let sync_run_json: Option<SyncRunJson> = sync_run.map(SyncRunJson::from);
    Json(sync_run_json).into_response()
}
