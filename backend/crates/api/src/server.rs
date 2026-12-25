use axum::Router;
use axum::routing::get;

use crate::app_state::AppState;
use crate::route::{factory, floor, health, start_sync, sync_status};

/// The router with every route of the API.
pub fn router(app_state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health::health))
        .route("/api/factory", get(factory::factory))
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

    async fn get_json(path: &str) -> (StatusCode, Value) {
        let factory = factory_config::parse_factory(
            "features: { source: epic }\nlines:\n  development:\n    name: Development\n    steps:\n      - { name: Doing, label: \"dev::doing\", places: 1, expected_days: 1 }\n    ends_at: released\n",
        )
        .unwrap();
        // The pool never connects: neither route touches the database.
        let database = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://nobody@localhost/none")
            .unwrap();
        let app = router(AppState {
            factory: Arc::new(factory),
            database,
            gitlab: None,
        });
        let response = app
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn health_answers_ok() {
        let (status, body) = get_json("/api/health").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn starting_a_sync_without_gitlab_settings_says_so() {
        let factory = factory_config::parse_factory(
            "features: { source: epic }
lines:
  development:
    name: Development
    steps:
      - { name: Doing, label: \"dev::doing\", places: 1, expected_days: 1 }
    ends_at: released
",
        )
        .unwrap();
        let database = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://nobody@localhost/none")
            .unwrap();
        let app = router(AppState {
            factory: Arc::new(factory),
            database,
            gitlab: None,
        });
        let response = app
            .oneshot(Request::post("/api/sync").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert!(
            body["error"]
                .as_str()
                .unwrap()
                .contains("GitLab is not configured")
        );
    }

    #[tokio::test]
    async fn factory_serves_the_lines_in_order() {
        let (status, body) = get_json("/api/factory").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["lines"][0]["key"], "development");
        assert_eq!(body["lines"][0]["steps"][0]["label"], "dev::doing");
    }
}
