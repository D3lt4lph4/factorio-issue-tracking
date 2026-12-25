use axum::Router;
use axum::routing::get;

use crate::app_state::AppState;
use crate::route::{floor, floor_configuration, health, start_sync, sync_status};

/// The router with every route of the API.
pub fn router(app_state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health::health))
        .route(
            "/api/floor-configuration",
            get(floor_configuration::floor_configuration),
        )
        .route("/api/floor", get(floor::floor))
        .route(
            "/api/sync",
            get(sync_status::sync_status).post(start_sync::start_sync),
        )
        .with_state(app_state)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use serde_json::Value;
    use tower::ServiceExt;

    use super::*;

    /// The router of a floor of one line, without GitLab settings. The pool never connects: no route tested here touches
    /// the database.
    fn test_router() -> Router {
        let floor_configuration = factory_config::parse_floor_configuration(
            r#"
features: { source: epic }
factories: [{ name: Main, zone: A1 }]
lines:
  development:
    name: Development
    factory: Main
    steps:
      - { name: Doing, label: "dev::doing", places: 1, expected_days: 1 }
    ends_at: released
"#,
        )
        .unwrap();
        let database = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://nobody@localhost/none")
            .unwrap();
        router(AppState {
            floor_configuration: Arc::new(floor_configuration),
            database,
            gitlab_issue_source: None,
        })
    }

    async fn answer_to(request: Request<Body>) -> (StatusCode, Value) {
        let response = test_router().oneshot(request).await.unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&body).unwrap())
    }

    fn get(route_path: &str) -> Request<Body> {
        Request::get(route_path).body(Body::empty()).unwrap()
    }

    #[tokio::test]
    async fn the_health_route_answers_ok() {
        let (status, body) = answer_to(get("/api/health")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn starting_a_sync_without_gitlab_settings_says_so() {
        let request = Request::post("/api/sync").body(Body::empty()).unwrap();
        let (status, body) = answer_to(request).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert!(
            body["error"]
                .as_str()
                .unwrap()
                .contains("GitLab is not configured")
        );
    }

    #[tokio::test]
    async fn the_floor_configuration_route_serves_the_lines_in_order() {
        let (status, body) = answer_to(get("/api/floor-configuration")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["lines"][0]["key"], "development");
        assert_eq!(body["lines"][0]["steps"][0]["label"], "dev::doing");
    }

    #[tokio::test]
    async fn the_floor_configuration_route_serves_each_factory_with_its_zone() {
        let (_, body) = answer_to(get("/api/floor-configuration")).await;
        assert_eq!(
            body["factories"],
            serde_json::json!([{ "name": "Main", "zone": { "column_number": 1, "row_number": 1 } }])
        );
    }

    #[tokio::test]
    async fn the_floor_configuration_route_serves_the_factory_of_a_line() {
        let (_, body) = answer_to(get("/api/floor-configuration")).await;
        assert_eq!(body["lines"][0]["factory_name"], "Main");
    }
}
