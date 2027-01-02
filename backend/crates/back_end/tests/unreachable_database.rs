//! What the routes reading the database answer when it cannot be reached, and what they write to the server log.

#[path = "../../infrastructure/gitlab/tests/captured_log/captured_log.rs"]
mod captured_log;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::header::ACCEPT;
use axum::http::{Request, Response, StatusCode};
use factory_gitlab::GitlabClient;
use factory_host::system_clock::SystemClock;
use factory_host::system_pause::SystemPause;
use factory_interface::http::app_state::AppState;
use factory_interface::http::router::router;
use factory_postgres::postgres_repositories::PostgresRepositories;
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

use crate::captured_log::CapturedLog;

/// Nothing listens on port 1.
const UNREACHABLE_GITLAB_URL: &str = "http://127.0.0.1:1";
const UNREACHABLE_DATABASE_URL: &str = "postgres://nobody@127.0.0.1:1/none";

fn repository_document() -> String {
    let file_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
    factory_floor_configuration_document::json_document::document_of(
        &factory_host::factory_yaml_file::load_floor_configuration(&file_path).unwrap(),
    )
}

async fn answer_without_database(request: Request<Body>) -> (StatusCode, Value) {
    let token: &str = "no-token";
    let database: PgPool = PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(200))
        .connect_lazy(UNREACHABLE_DATABASE_URL)
        .unwrap();
    let app: Router = router(AppState {
        // Never asked: a sync is recorded in the database before anything is read from GitLab.
        gitlab_reader: Some(Arc::new(
            GitlabClient::new(UNREACHABLE_GITLAB_URL, token).unwrap(),
        )),
        floor_configurations: Arc::new(PostgresRepositories::new(database.clone())),
        copy_of_gitlab_repositories: PostgresRepositories::of_copy_of_gitlab(database),
        clock: Arc::new(SystemClock),
        pause: Arc::new(SystemPause),
        performed_sync_run: Arc::default(),
    });
    let response: Response<Body> = app.oneshot(request).await.unwrap();
    let status: StatusCode = response.status();
    let body: Bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap())
}

fn get(route_path: &str) -> Request<Body> {
    Request::get(route_path).body(Body::empty()).unwrap()
}

/// The whole answer is compared, but for the time: it holds no text of the database driver.
fn assert_tells_only(body: &Value, user_message: &str) {
    let keys: Vec<&String> = body.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["error_message"]);
    let user_message_with_time_as_zeros: String = body["error_message"]
        .as_str()
        .unwrap()
        .replace(|character: char| character.is_ascii_digit(), "0");
    assert_eq!(
        user_message_with_time_as_zeros,
        format!("{user_message} (see the server log at 00:00:00 UTC).")
    );
}

#[tokio::test]
async fn the_floor_answers_an_internal_error_when_the_database_is_unreachable() {
    let (status, body): (StatusCode, Value) = answer_without_database(get("/api/floor")).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_tells_only(&body, "The floor could not be loaded");
}

#[tokio::test]
async fn the_configuration_answers_an_internal_error_when_the_database_is_unreachable() {
    for route_path in [
        "/api/floor-configuration",
        "/api/floor-configuration?only=floor-plan",
    ] {
        let (status, body): (StatusCode, Value) = answer_without_database(get(route_path)).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_tells_only(&body, "The configuration could not be loaded");
    }
}

#[tokio::test]
async fn the_sync_runs_answer_an_internal_error_when_the_database_is_unreachable() {
    for (address, user_message) in [
        ("/api/sync-runs", "The sync runs could not be loaded"),
        (
            "/api/sync-runs?only=latest-sync-run",
            "The latest sync run could not be loaded",
        ),
        (
            "/api/sync-runs?only=last-succeeded-sync-run",
            "The last succeeded sync run could not be loaded",
        ),
    ] {
        let (status, body): (StatusCode, Value) = answer_without_database(get(address)).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_tells_only(&body, user_message);
    }
}

#[tokio::test]
async fn a_sync_run_answers_an_internal_error_when_the_database_is_unreachable() {
    let (status, body): (StatusCode, Value) =
        answer_without_database(get("/api/sync-runs/1")).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_tells_only(&body, "The sync run could not be loaded");
}

#[tokio::test]
async fn the_configuration_as_yaml_answers_an_internal_error_when_the_database_is_unreachable() {
    let request: Request<Body> = Request::get("/api/floor-configuration")
        .header(ACCEPT, "application/yaml")
        .body(Body::empty())
        .unwrap();
    let (status, body): (StatusCode, Value) = answer_without_database(request).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_tells_only(&body, "The configuration could not be exported");
}

#[tokio::test]
async fn starting_a_sync_answers_an_internal_error_when_the_database_is_unreachable() {
    let request: Request<Body> = Request::post("/api/sync-runs").body(Body::empty()).unwrap();
    let (status, body): (StatusCode, Value) = answer_without_database(request).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_tells_only(&body, "The sync could not be started");
}

#[tokio::test]
async fn the_log_of_a_failed_request_tells_its_route_its_action_then_its_cause() {
    let captured_log: CapturedLog = CapturedLog::start();
    answer_without_database(get("/api/floor")).await;
    let log: String = captured_log.text();
    assert!(
        log.contains("ERROR") && log.contains("GET /api/floor: loading the configuration in force: the database query failed while loading the newest floor configuration: pool timed out"),
        "{log}"
    );
}

#[tokio::test]
async fn saving_a_configuration_answers_an_internal_error_when_the_database_is_unreachable() {
    let request: Request<Body> = Request::put("/api/floor-configuration")
        .body(Body::from(repository_document()))
        .unwrap();
    let (status, body): (StatusCode, Value) = answer_without_database(request).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_tells_only(&body, "The configuration could not be saved");
}
