use axum::Router;
use axum::routing::get;

use crate::app_state::AppState;
use crate::route::{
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

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use chrono::Utc;
    use factory_postgres::floor_configuration::SavedFloorConfiguration;
    use http_body_util::BodyExt;
    use serde_json::Value;
    use tower::ServiceExt;

    use super::*;
    use crate::configuration_in_force::{CheckedConfiguration, ConfigurationInForce};
    use axum::body::Bytes;
    use axum::http::Response;
    use sqlx::PgPool;

    /// The router of a floor of one line, without GitLab settings. The pool never connects: no route tested here touches
    /// the database.
    fn test_router() -> Router {
        let saved_floor_configuration: SavedFloorConfiguration = SavedFloorConfiguration {
            // Nothing here depends on the number under which it was saved.
            id: 1,
            saved_at: Utc::now(),
            document: r#"{
                "features": { "source": "epic" },
                "factories": [{ "name": "Main", "zone": "A1" }],
                "lines": { "development": {
                    "name": "Development", "factory": "Main", "main_label": "cat::dev", "ends_at": "released",
                    "steps": [{ "name": "Doing", "label": "dev::doing", "place_count": 1, "expected_days": 1 }]
                } }
            }"#
            .to_string(),
        };
        let database: PgPool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://nobody@localhost/none")
            .unwrap();
        router(AppState {
            configuration_in_force: ConfigurationInForce::new(CheckedConfiguration::of(
                saved_floor_configuration,
            )),
            database,
            gitlab_client: None,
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
    async fn starting_a_sync_without_gitlab_settings_says_so() {
        let request: Request<Body> = Request::post("/api/sync").body(Body::empty()).unwrap();
        let (status, body): (StatusCode, Value) = answer_to(request).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert!(
            body["error_message"]
                .as_str()
                .unwrap()
                .contains("GitLab is not configured")
        );
    }

    #[tokio::test]
    async fn the_floor_configuration_route_serves_each_line_with_its_steps() {
        let (status, body): (StatusCode, Value) = answer_to(get("/api/floor-configuration")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["lines"][0]["key"], "development");
        assert_eq!(body["lines"][0]["steps"][0]["label"], "dev::doing");
    }

    #[tokio::test]
    async fn the_floor_configuration_route_serves_each_factory_with_its_zone_and_direction() {
        let (_, body): (StatusCode, Value) = answer_to(get("/api/floor-configuration")).await;
        assert_eq!(
            body["factories"],
            serde_json::json!([{ "name": "Main", "zone": { "column_number": 1, "row_number": 1 }, "flows": "right" }])
        );
    }

    #[tokio::test]
    async fn the_floor_configuration_route_serves_the_factory_of_a_line() {
        let (_, body): (StatusCode, Value) = answer_to(get("/api/floor-configuration")).await;
        assert_eq!(body["lines"][0]["factory_name"], "Main");
    }
}
