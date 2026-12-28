use axum::Json;
use axum::extract::State;
use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::computed::copying_from_gitlab::sync_status::SyncStatus;
use factory_postgres::StoreError;

use crate::api_error::{ApiError, FailedAction};
use crate::app_state::AppState;

/// GET /api/sync: the latest sync run and the last succeeded one (either `null` when there is none).
pub async fn sync_status(State(app_state): State<AppState>) -> Result<Json<SyncStatus>, ApiError> {
    let latest_sync_run: Option<SyncRun> = factory_postgres::sync_run::latest(&app_state.database)
        .await
        .map_err(sync_status_not_loaded)?;
    let last_succeeded_sync_run: Option<SyncRun> =
        factory_postgres::sync_run::last_succeeded(&app_state.database)
            .await
            .map_err(sync_status_not_loaded)?;
    Ok(Json(SyncStatus {
        latest_sync_run,
        last_succeeded_sync_run,
    }))
}

fn sync_status_not_loaded(store_error: StoreError) -> ApiError {
    ApiError::logged(
        FailedAction {
            route: "GET /api/sync",
            action: "loading the sync status",
            user_message: "The state of the sync could not be loaded",
        },
        store_error,
    )
}
