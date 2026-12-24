//! What the routes reading the database answer when it cannot be reached.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use factory_api::{AppState, router};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

/// Nothing listens on port 1.
const UNREACHABLE_DATABASE_URL: &str = "postgres://nobody@127.0.0.1:1/none";

async fn answer_without_database(route_path: &str) -> (StatusCode, Value) {
    let factory_file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
    let app = router(AppState {
        factory: Arc::new(factory_config::load_factory(&factory_file).unwrap()),
        database: PgPoolOptions::new()
            .acquire_timeout(Duration::from_millis(200))
            .connect_lazy(UNREACHABLE_DATABASE_URL)
            .unwrap(),
        gitlab: None,
    });
    let response = app
        .oneshot(Request::get(route_path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap())
}

/// The text itself is not pinned: only that `error` is the one key and holds a message.
fn assert_holds_only_an_error_message(body: &Value) {
    let keys: Vec<&String> = body.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["error"]);
    assert!(!body["error"].as_str().unwrap().is_empty());
}

#[tokio::test]
async fn the_floor_answers_an_internal_error_when_the_database_is_unreachable() {
    let (status, body) = answer_without_database("/api/floor").await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_holds_only_an_error_message(&body);
}

#[tokio::test]
async fn the_sync_status_answers_an_internal_error_when_the_database_is_unreachable() {
    let (status, body) = answer_without_database("/api/sync").await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_holds_only_an_error_message(&body);
}
