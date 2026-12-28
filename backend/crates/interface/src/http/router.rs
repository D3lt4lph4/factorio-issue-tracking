use axum::Router;
use axum::routing::get;

use crate::http::app_state::AppState;
use crate::http::route::{
    export_floor_configuration, floor, floor_configuration, health, save_floor_configuration,
    start_sync, sync_status, written_floor_configuration,
};

/// The router with every route of the API.
pub fn router(app_state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health::health))
        .route(
            "/api/floor-configuration",
            get(floor_configuration::floor_configuration),
        )
        .route(
            "/api/floor-configuration/written",
            get(written_floor_configuration::written_floor_configuration)
                .put(save_floor_configuration::save_floor_configuration),
        )
        .route(
            "/api/floor-configuration/factory.yaml",
            get(export_floor_configuration::export_floor_configuration),
        )
        .route("/api/floor", get(floor::floor))
        .route(
            "/api/sync",
            get(sync_status::sync_status).post(start_sync::start_sync),
        )
        .with_state(app_state)
}
