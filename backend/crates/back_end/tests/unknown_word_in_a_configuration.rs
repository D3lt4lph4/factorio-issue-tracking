//! What the configuration routes answer about a document where a closed list holds a word that is not on it, without GitLab and
//! without a database. Such a document is not read as a configuration, so the checks do not run and only the unknown words are told.

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::{Request, Response, StatusCode};
use chrono::Utc;
use factory_application::configuration_in_force::{CheckedConfiguration, ConfigurationInForce};
use factory_application::ports::repositories::floor_configuration_repository::SavedFloorConfiguration;
use factory_floor_configuration_document::json_document::floor_configuration_in_document;
use factory_host::system_clock::SystemClock;
use factory_interface::http::app_state::AppState;
use factory_interface::http::router::router;
use factory_postgres::postgres_repositories::PostgresRepositories;
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

const WRITTEN_ROUTE: &str = "/api/floor-configuration/written";

/// A factory that flows a way that does not exist, and a step without a place.
const DOCUMENT_WITH_AN_UNKNOWN_WORD_AND_ANOTHER_FAULT: &str = r#"{
    "features": { "source": "epic" },
    "factories": [{ "name": "Main", "zone": "A1", "flows": "left" }],
    "lines": { "development": {
        "name": "Development", "factory": "Main", "main_label": "cat::dev", "ends_at": "released",
        "steps": [{ "name": "Doing", "label": "dev::doing", "place_count": 0, "expected_days": 1 }]
    } }
}"#;

fn unknown_word_fault() -> Value {
    serde_json::json!({
        "message": "factory `Main` flows `left`, which is unknown; allowed values are right, down, up",
        "place": ["factories", 0, "flows"],
    })
}

fn step_without_a_place_fault() -> Value {
    serde_json::json!({
        "message": "step `Doing` of line `development` has place_count = 0; place_count must be at least 1",
        "place": ["lines", "development", "steps", 0, "place_count"],
    })
}

/// The answer of a program whose stored configuration is this document. The pool never connects: a refused configuration
/// is not stored.
async fn answer_with_stored(document: &str, request: Request<Body>) -> (StatusCode, Value) {
    let saved_floor_configuration: SavedFloorConfiguration = SavedFloorConfiguration {
        // Nothing here depends on the number under which it was saved.
        id: 1,
        saved_at: Utc::now(),
        document: document.to_string(),
        floor_configuration: floor_configuration_in_document(document),
    };
    let database: PgPool = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://nobody@localhost/none")
        .unwrap();
    let app: Router = router(AppState {
        configuration_in_force: ConfigurationInForce::new(CheckedConfiguration::of(
            saved_floor_configuration,
        )),
        floor_configurations: Arc::new(PostgresRepositories::new(database.clone())),
        copy_of_gitlab_repositories: PostgresRepositories::of_copy_of_gitlab(database),
        gitlab_reader: None,
        clock: Arc::new(SystemClock),
    });
    let response: Response<Body> = app.oneshot(request).await.unwrap();
    let status: StatusCode = response.status();
    let body: Bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap())
}

/// The answer to saving this document.
async fn answer_to_saving(document: String) -> (StatusCode, Value) {
    let request: Request<Body> = Request::put(WRITTEN_ROUTE)
        .body(Body::from(document))
        .unwrap();
    answer_with_stored(DOCUMENT_WITH_AN_UNKNOWN_WORD_AND_ANOTHER_FAULT, request).await
}

/// The answer of the route that reads the configuration as written.
async fn answer_to_reading() -> (StatusCode, Value) {
    let request: Request<Body> = Request::get(WRITTEN_ROUTE).body(Body::empty()).unwrap();
    answer_with_stored(DOCUMENT_WITH_AN_UNKNOWN_WORD_AND_ANOTHER_FAULT, request).await
}

#[tokio::test]
async fn saving_a_document_with_an_unknown_word_is_refused_for_that_word_alone() {
    let (status, body): (StatusCode, Value) =
        answer_to_saving(DOCUMENT_WITH_AN_UNKNOWN_WORD_AND_ANOTHER_FAULT.to_string()).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["placed_faults"],
        serde_json::json!([unknown_word_fault()])
    );
}

#[tokio::test]
async fn saving_the_document_once_its_unknown_word_is_corrected_tells_its_other_fault() {
    let (status, body): (StatusCode, Value) = answer_to_saving(
        DOCUMENT_WITH_AN_UNKNOWN_WORD_AND_ANOTHER_FAULT.replace("\"left\"", "\"right\""),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["placed_faults"],
        serde_json::json!([step_without_a_place_fault()])
    );
}

#[tokio::test]
async fn a_stored_document_with_an_unknown_word_is_read_with_the_fault_of_that_word_alone() {
    let (status, body): (StatusCode, Value) = answer_to_reading().await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["placed_faults"],
        serde_json::json!([unknown_word_fault()])
    );
}

/// So that it can be repaired on the page.
#[tokio::test]
async fn a_stored_document_with_an_unknown_word_is_still_served_as_written() {
    let (_, body): (StatusCode, Value) = answer_to_reading().await;
    assert_eq!(
        body["written_floor_configuration"]["factories"][0]["flows"],
        "left"
    );
}
