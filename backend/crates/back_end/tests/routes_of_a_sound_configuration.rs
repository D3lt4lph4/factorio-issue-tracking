//! What some routes answer for a sound configuration, on a floor of one line, without GitLab and without a database.

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::header::{ACCEPT, CONTENT_TYPE};
use axum::http::{Request, Response, StatusCode};
use chrono::Utc;
use factory_application::ports::repositories::floor_configuration_repository::{
    FloorConfigurationRepository, SavedFloorConfiguration,
};
use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_floor_configuration_document::json_document::floor_configuration_in_document;
use factory_host::system_clock::SystemClock;
use factory_host::system_pause::SystemPause;
use factory_interface::http::app_state::AppState;
use factory_interface::http::router::router;
use factory_postgres::postgres_repositories::PostgresRepositories;
use futures::future::{BoxFuture, FutureExt};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

const FLOOR_PLAN_ADDRESS: &str = "/api/floor-configuration?only=floor-plan";

/// Always holds the same configuration, of one line.
struct OneLineConfiguration;

impl FloorConfigurationRepository for OneLineConfiguration {
    fn newest(&self) -> BoxFuture<'_, Result<Option<SavedFloorConfiguration>, RepositoryError>> {
        let document: &str = r#"{
            "features": { "source": "epic" },
            "factories": [{ "name": "Main", "zone": "A1" }],
            "lines": { "development": {
                "name": "Development", "factory": "Main", "main_label": "cat::dev", "ends_at": "released",
                "steps": [{ "name": "Doing", "label": "dev::doing", "place_count": 1, "expected_days": 1 }]
            } }
        }"#;
        let saved_floor_configuration: SavedFloorConfiguration = SavedFloorConfiguration {
            // Nothing here depends on the number under which it was saved.
            id: 1,
            saved_at: Utc::now(),
            floor_configuration: floor_configuration_in_document(document),
        };
        async { Ok(Some(saved_floor_configuration)) }.boxed()
    }

    fn save<'a>(
        &'a self,
        _floor_configuration: &'a FloorConfiguration,
    ) -> BoxFuture<'a, Result<SavedFloorConfiguration, RepositoryError>> {
        unimplemented!("no test here saves a configuration")
    }
}

/// The router of a floor of one line, without GitLab settings. The pool never connects: no route tested here touches
/// the database.
fn test_router() -> Router {
    let database: PgPool = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://nobody@localhost/none")
        .unwrap();
    router(AppState {
        floor_configurations: Arc::new(OneLineConfiguration),
        copy_of_gitlab_repositories: PostgresRepositories::of_copy_of_gitlab(database),
        gitlab_reader: None,
        clock: Arc::new(SystemClock),
        pause: Arc::new(SystemPause),
        performed_sync_run: Arc::default(),
    })
}

async fn answer_to(request: Request<Body>) -> (StatusCode, Value) {
    let response: Response<Body> = test_router().oneshot(request).await.unwrap();
    let status: StatusCode = response.status();
    let body: Bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap())
}

fn get(route_path: &str) -> Request<Body> {
    Request::get(route_path).body(Body::empty()).unwrap()
}

#[tokio::test]
async fn the_health_route_answers_ok() {
    let (status, body): (StatusCode, Value) = answer_to(get("/api/health")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn a_sync_without_gitlab_settings_is_refused_with_the_reason() {
    let request: Request<Body> = Request::post("/api/sync-runs").body(Body::empty()).unwrap();
    let (status, body): (StatusCode, Value) = answer_to(request).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(
        body["error_message"]
            .as_str()
            .unwrap()
            .contains("GitLab is not configured")
    );
    assert_eq!(body["running_sync_run"], Value::Null);
}

#[tokio::test]
async fn the_floor_plan_serves_each_line_with_its_steps() {
    let (status, body): (StatusCode, Value) = answer_to(get(FLOOR_PLAN_ADDRESS)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["lines"][0]["key"], "development");
    assert_eq!(body["lines"][0]["steps"][0]["label"], "dev::doing");
}

#[tokio::test]
async fn the_floor_plan_serves_each_factory_with_its_zone_and_direction() {
    let (_, body): (StatusCode, Value) = answer_to(get(FLOOR_PLAN_ADDRESS)).await;
    assert_eq!(
        body["factories"],
        serde_json::json!([{ "name": "Main", "zone": { "column_number": 1, "row_number": 1 }, "flows": "right" }])
    );
}

#[tokio::test]
async fn the_floor_plan_serves_the_factory_of_a_line() {
    let (_, body): (StatusCode, Value) = answer_to(get(FLOOR_PLAN_ADDRESS)).await;
    assert_eq!(body["lines"][0]["factory_name"], "Main");
}

#[tokio::test]
async fn the_floor_configuration_route_serves_the_configuration_as_written() {
    let (status, body): (StatusCode, Value) = answer_to(get("/api/floor-configuration")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["factories"][0]["zone"], "A1");
}

/// The media type of what the configuration is answered in to a request that accepts this.
async fn media_type_answered_to(accepted: &str) -> String {
    media_type_answered_at("/api/floor-configuration", accepted).await
}

async fn media_type_answered_at(address: &str, accepted: &str) -> String {
    let request: Request<Body> = Request::get(address)
        .header(ACCEPT, accepted)
        .body(Body::empty())
        .unwrap();
    let response: Response<Body> = test_router().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    response.headers()[CONTENT_TYPE]
        .to_str()
        .unwrap()
        .to_string()
}

#[tokio::test]
async fn the_configuration_is_served_as_yaml_to_a_request_that_accepts_yaml() {
    for accepted in ["application/yaml", "text/html, Application/YAML;q=0.9"] {
        assert_eq!(media_type_answered_to(accepted).await, "application/yaml");
    }
}

#[tokio::test]
async fn the_configuration_is_served_as_json_to_a_request_that_does_not_name_yaml() {
    for accepted in ["*/*", "application/json"] {
        assert_eq!(media_type_answered_to(accepted).await, "application/json");
    }
}

#[tokio::test]
async fn a_sync_run_whose_id_is_no_number_is_not_found() {
    let (status, body): (StatusCode, Value) = answer_to(get("/api/sync-runs/latest")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error_message"], "There is no such sync run.");
}

#[tokio::test]
async fn the_floor_plan_is_served_as_json_even_to_a_request_that_accepts_yaml() {
    assert_eq!(
        media_type_answered_at(FLOOR_PLAN_ADDRESS, "application/yaml").await,
        "application/json"
    );
}

#[tokio::test]
async fn an_unknown_selection_is_a_bad_request() {
    for address in [
        "/api/floor-configuration?only=latest-sync-run",
        "/api/floor-configuration?only=",
        "/api/sync-runs?only=floor-plan",
        "/api/sync-runs?only=latest-sync-run&only=last-succeeded-sync-run",
    ] {
        let (status, body): (StatusCode, Value) = answer_to(get(address)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{address}");
        assert_eq!(
            body["error_message"],
            "This address does not know what is asked for with `only`."
        );
    }
}

#[tokio::test]
async fn the_addresses_that_the_contract_no_longer_has_are_not_found() {
    for address in ["/api/floor-plan", "/api/sync-status"] {
        let response: Response<Body> = test_router().oneshot(get(address)).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{address}");
    }
}
