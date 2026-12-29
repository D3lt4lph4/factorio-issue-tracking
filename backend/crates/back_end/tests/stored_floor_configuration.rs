//! The floor configuration in a real Postgres: saved and loaded, imported at start-up, read, replaced and exported through the routes.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set.

#[path = "../../infrastructure/gitlab/tests/captured_log/captured_log.rs"]
mod captured_log;
#[path = "../../infrastructure/postgres/tests/test_database/test_database.rs"]
mod test_database;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::{Request, Response, StatusCode};
use factory_application::configuration_in_force::{CheckedConfiguration, ConfigurationInForce};
use factory_application::ports::repositories::floor_configuration_repository::SavedFloorConfiguration;
use factory_application::use_cases::commands::floor_configuration::import_first_configuration::ImportFirstConfigurationError;
use factory_application::use_cases::processes::start_up::stored_or_imported_configuration::stored_or_imported_configuration;
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::line::Line;
use factory_domain::aggregates::sync_run::SyncRun;
use factory_floor_configuration_document::json_document::{
    document_of, floor_configuration_in_document,
};
use factory_floor_configuration_document::yaml_document::floor_configuration_in_yaml;
use factory_gitlab::GitlabClient;
use factory_host::factory_yaml_file::{FactoryYamlFile, load_floor_configuration};
use factory_host::system_clock::SystemClock;
use factory_interface::http::app_state::AppState;
use factory_interface::http::router::router;
use factory_postgres::postgres_repositories::PostgresRepositories;
use factory_postgres::{StoreError, floor_configuration};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::captured_log::CapturedLog;
use crate::test_database::TestDatabase;

/// Nothing listens on port 1.
const UNREACHABLE_GITLAB_URL: &str = "http://127.0.0.1:1";
const WRITTEN_ROUTE: &str = "/api/floor-configuration/written";
/// The places in `factory.yaml`: the development line and its review step.
const DEVELOPMENT_LINE_INDEX: usize = 3;
const REVIEW_STEP_INDEX: usize = 1;
/// One step place too few: the fault the checks find in `faulty_document`.
const NO_PLACE_COUNT: u32 = 0;

fn repository_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml")
}

fn repository_configuration() -> FloorConfiguration {
    load_floor_configuration(&repository_file()).unwrap()
}

fn development_line_of(floor_configuration: &mut FloorConfiguration) -> &mut Line {
    &mut floor_configuration.lines[DEVELOPMENT_LINE_INDEX]
}

/// The repository's configuration with its development line named `line_name`.
fn configuration_naming_development(line_name: &str) -> FloorConfiguration {
    let mut floor_configuration: FloorConfiguration = repository_configuration();
    development_line_of(&mut floor_configuration).name = line_name.to_string();
    floor_configuration
}

/// A configuration that the checks refuse: a step without a place.
fn faulty_document() -> String {
    let mut floor_configuration: FloorConfiguration = repository_configuration();
    development_line_of(&mut floor_configuration).steps[REVIEW_STEP_INDEX].place_count =
        NO_PLACE_COUNT;
    document_of(&floor_configuration)
}

/// The configuration a program starts with on this database, given this file.
async fn configuration_at_start(
    pool: &PgPool,
    file_path: PathBuf,
) -> Result<CheckedConfiguration, ImportFirstConfigurationError> {
    stored_or_imported_configuration(
        &FactoryYamlFile { path: file_path },
        &PostgresRepositories::new(pool.clone()),
    )
    .await
}

/// The routes as they are after a start on this database, with a GitLab nobody answers for.
async fn started_app(test_database: &TestDatabase) -> Router {
    let checked_configuration: CheckedConfiguration =
        configuration_at_start(&test_database.pool, repository_file())
            .await
            .unwrap();
    let token: &str = "no-token";
    router(AppState {
        configuration_in_force: ConfigurationInForce::new(checked_configuration),
        floor_configurations: Arc::new(PostgresRepositories::new(test_database.pool.clone())),
        copy_of_gitlab_repositories: PostgresRepositories::of_copy_of_gitlab(
            test_database.pool.clone(),
        ),
        gitlab_reader: Some(Arc::new(
            GitlabClient::new(UNREACHABLE_GITLAB_URL, token).unwrap(),
        )),
        clock: Arc::new(SystemClock),
    })
}

async fn text_answer(app: &Router, request: Request<Body>) -> (StatusCode, String) {
    let response: Response<Body> = app.clone().oneshot(request).await.unwrap();
    let status: StatusCode = response.status();
    let body: Bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

async fn get(app: &Router, route_path: &str) -> (StatusCode, Value) {
    let request: Request<Body> = Request::get(route_path).body(Body::empty()).unwrap();
    let (status, body): (StatusCode, String) = text_answer(app, request).await;
    (status, serde_json::from_str(&body).unwrap())
}

async fn put_document(app: &Router, document: String) -> (StatusCode, Value) {
    let request: Request<Body> = Request::put(WRITTEN_ROUTE)
        .body(Body::from(document))
        .unwrap();
    let (status, body): (StatusCode, String) = text_answer(app, request).await;
    (status, serde_json::from_str(&body).unwrap())
}

async fn saved_configuration_count(test_database: &TestDatabase) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM floor_configuration")
        .fetch_one(&test_database.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_database_without_a_saved_configuration_has_no_newest_one() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let newest_configuration: Result<Option<SavedFloorConfiguration>, StoreError> =
        floor_configuration::newest(&test_database.pool).await;
    assert_eq!(newest_configuration.unwrap(), None);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_newest_configuration_is_the_one_saved_last() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    floor_configuration::save(pool, r#"{"saved": "first"}"#)
        .await
        .unwrap();
    let last_saved_configuration: SavedFloorConfiguration =
        floor_configuration::save(pool, r#"{"saved": "last"}"#)
            .await
            .unwrap();
    let newest_configuration: Option<SavedFloorConfiguration> =
        floor_configuration::newest(pool).await.unwrap();
    assert_eq!(newest_configuration, Some(last_saved_configuration));
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_configuration_is_saved_exactly_as_written() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let document_with_keys_out_of_order: &str = r#"{"lines": {"zeta": 1, "alpha": 2}}"#;
    let saved_floor_configuration: SavedFloorConfiguration =
        floor_configuration::save(&test_database.pool, document_with_keys_out_of_order)
            .await
            .unwrap();
    assert_eq!(
        saved_floor_configuration.document,
        document_with_keys_out_of_order
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn saving_a_configuration_keeps_the_earlier_ones() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let save_count: i64 = 2;
    for _ in 0..save_count {
        floor_configuration::save(&test_database.pool, "{}")
            .await
            .unwrap();
    }
    assert_eq!(saved_configuration_count(&test_database).await, save_count);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_first_start_imports_the_file() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let _app: Router = started_app(&test_database).await;
    let newest_configuration: SavedFloorConfiguration =
        floor_configuration::newest(&test_database.pool)
            .await
            .unwrap()
            .unwrap();
    assert_eq!(
        floor_configuration_in_document(&newest_configuration.document).unwrap(),
        repository_configuration()
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_later_start_uses_the_stored_configuration_without_reading_the_file() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let document: String = document_of(&configuration_naming_development("Stored"));
    let saved_floor_configuration: SavedFloorConfiguration =
        floor_configuration::save(pool, &document).await.unwrap();
    let missing_file: PathBuf = PathBuf::from("does-not-exist.yaml");
    let checked_configuration: CheckedConfiguration =
        configuration_at_start(pool, missing_file).await.unwrap();
    assert_eq!(
        checked_configuration.saved_floor_configuration,
        saved_floor_configuration
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_first_start_without_a_file_to_import_stops_with_nothing_stored() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let missing_file: PathBuf = PathBuf::from("does-not-exist.yaml");
    let checked_configuration: Result<CheckedConfiguration, ImportFirstConfigurationError> =
        configuration_at_start(&test_database.pool, missing_file).await;
    assert!(matches!(
        checked_configuration,
        Err(ImportFirstConfigurationError::File(_))
    ));
    assert_eq!(saved_configuration_count(&test_database).await, 0);
    test_database.drop_schema().await;
}

/// An app started on a stored configuration that the checks refuse.
async fn app_with_faulty_configuration(test_database: &TestDatabase) -> Router {
    floor_configuration::save(&test_database.pool, &faulty_document())
        .await
        .unwrap();
    started_app(test_database).await
}

#[tokio::test]
async fn a_stored_configuration_that_fails_the_checks_is_served_with_its_faults() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = app_with_faulty_configuration(&test_database).await;
    let (status, body): (StatusCode, Value) = get(&app, WRITTEN_ROUTE).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["written_floor_configuration"]["lines"]["development"]["steps"][REVIEW_STEP_INDEX]["place_count"],
        NO_PLACE_COUNT
    );
    assert_eq!(
        body["placed_faults"][0]["place"],
        serde_json::json!([
            "lines",
            "development",
            "steps",
            REVIEW_STEP_INDEX,
            "place_count"
        ])
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_stored_configuration_that_fails_the_checks_gives_no_floor_but_a_clear_message() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = app_with_faulty_configuration(&test_database).await;
    for route_path in ["/api/floor", "/api/floor-configuration"] {
        let (status, body): (StatusCode, Value) = get(&app, route_path).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        let error_message: &str = body["error_message"].as_str().unwrap();
        assert!(
            error_message.contains("no longer passes the checks"),
            "{error_message}"
        );
    }
    test_database.drop_schema().await;
}

#[tokio::test]
async fn no_sync_starts_while_the_stored_configuration_fails_the_checks() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = app_with_faulty_configuration(&test_database).await;
    let request: Request<Body> = Request::post("/api/sync").body(Body::empty()).unwrap();
    let (status, _): (StatusCode, String) = text_answer(&app, request).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    let latest_sync_run: Result<Option<SyncRun>, StoreError> =
        factory_postgres::sync_run::latest(&test_database.pool).await;
    assert_eq!(latest_sync_run.unwrap(), None);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn saving_a_repaired_configuration_brings_the_floor_back() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = app_with_faulty_configuration(&test_database).await;
    let (status, _): (StatusCode, Value) =
        put_document(&app, document_of(&repository_configuration())).await;
    assert_eq!(status, StatusCode::OK);
    let (floor_status, _): (StatusCode, Value) = get(&app, "/api/floor").await;
    assert_eq!(floor_status, StatusCode::OK);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_configuration_as_written_is_saved_back_unchanged() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = started_app(&test_database).await;
    let (_, body): (StatusCode, Value) = get(&app, WRITTEN_ROUTE).await;
    let (status, _): (StatusCode, Value) =
        put_document(&app, body["written_floor_configuration"].to_string()).await;
    assert_eq!(status, StatusCode::OK);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_saved_configuration_is_answered_validated() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = started_app(&test_database).await;
    let document: String = document_of(&configuration_naming_development("Renamed"));
    let (_, saved_answer): (StatusCode, Value) = put_document(&app, document).await;
    assert_eq!(
        saved_answer["lines"][DEVELOPMENT_LINE_INDEX]["name"],
        "Renamed"
    );
    let (_, floor_plan): (StatusCode, Value) = get(&app, "/api/floor-configuration").await;
    assert_eq!(saved_answer, floor_plan);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_floor_no_longer_shows_a_line_once_a_configuration_without_it_is_saved() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = started_app(&test_database).await;
    let mut floor_configuration: FloorConfiguration = repository_configuration();
    floor_configuration
        .lines
        .retain(|line: &Line| line.key != "bugs");
    let remaining_line_count: usize = floor_configuration.lines.len();
    put_document(&app, document_of(&floor_configuration)).await;
    let (_, floor): (StatusCode, Value) = get(&app, "/api/floor").await;
    assert_eq!(
        floor["line_floors"].as_array().unwrap().len(),
        remaining_line_count
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_saved_configuration_is_the_one_of_the_next_start() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let first_app: Router = started_app(&test_database).await;
    let document: String = document_of(&configuration_naming_development("Renamed"));
    put_document(&first_app, document).await;
    let second_app: Router = started_app(&test_database).await;
    let (_, floor_plan): (StatusCode, Value) = get(&second_app, "/api/floor-configuration").await;
    assert_eq!(
        floor_plan["lines"][DEVELOPMENT_LINE_INDEX]["name"],
        "Renamed"
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_refused_configuration_is_answered_with_its_faults() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = started_app(&test_database).await;
    let (status, body): (StatusCode, Value) = put_document(&app, faulty_document()).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["placed_faults"],
        serde_json::json!([{
            "message": "step `Review` of line `development` has place_count = 0; place_count must be at least 1",
            "place": ["lines", "development", "steps", REVIEW_STEP_INDEX, "place_count"],
        }])
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_refused_configuration_is_not_stored() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = started_app(&test_database).await;
    put_document(&app, faulty_document()).await;
    let imported_at_start_configuration_count: i64 = 1;
    assert_eq!(
        saved_configuration_count(&test_database).await,
        imported_at_start_configuration_count
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_refused_configuration_leaves_the_one_in_force() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = started_app(&test_database).await;
    let (_, configuration_before): (StatusCode, Value) =
        get(&app, "/api/floor-configuration").await;
    put_document(&app, faulty_document()).await;
    let (_, configuration_after): (StatusCode, Value) = get(&app, "/api/floor-configuration").await;
    assert_eq!(configuration_after, configuration_before);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_body_without_the_shape_of_a_configuration_is_refused_at_the_wrong_field() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = started_app(&test_database).await;
    let body_without_zone: &str =
        r#"{"features": {"source": "epic"}, "factories": [{"name": "Main", "zone": null}]}"#;
    let (status, body): (StatusCode, Value) =
        put_document(&app, body_without_zone.to_string()).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["placed_faults"][0]["place"],
        serde_json::json!(["factories", 0, "zone"])
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_log_of_a_refused_save_tells_its_route_with_the_place_of_the_fault() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = started_app(&test_database).await;
    let captured_log: CapturedLog = CapturedLog::start();
    put_document(&app, faulty_document()).await;
    let log: String = captured_log.text();
    assert!(
        log.contains("PUT /api/floor-configuration/written: checking the configuration to save, not saved: lines.development.steps[1].place_count: step `Review`"),
        "{log}"
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_exported_yaml_read_back_gives_the_configuration_in_force() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = started_app(&test_database).await;
    let name_that_yaml_must_quote: &str = "Renamed: \"now\"";
    let floor_configuration: FloorConfiguration =
        configuration_naming_development(name_that_yaml_must_quote);
    put_document(&app, document_of(&floor_configuration)).await;
    let request: Request<Body> = Request::get("/api/floor-configuration/factory.yaml")
        .body(Body::empty())
        .unwrap();
    let (status, yaml_text): (StatusCode, String) = text_answer(&app, request).await;
    assert_eq!(status, StatusCode::OK);
    let exported_floor_configuration: FloorConfiguration =
        floor_configuration_in_yaml(&yaml_text).unwrap();
    assert_eq!(exported_floor_configuration, floor_configuration);
    test_database.drop_schema().await;
}
