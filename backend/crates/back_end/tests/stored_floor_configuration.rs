//! The floor configuration in a real Postgres: saved and loaded, imported at start-up, read, replaced and exported through the routes.
//! Each test fails unless `TEST_DATABASE_URL` names a Postgres server (see `test_database`).

#[path = "../../infrastructure/gitlab/tests/captured_log/captured_log.rs"]
mod captured_log;
#[path = "../../infrastructure/postgres/tests/test_database/test_database.rs"]
mod test_database;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::header::ACCEPT;
use axum::http::{Request, Response, StatusCode};
use factory_application::configuration_in_force::ConfigurationInForce;
use factory_application::ports::repositories::floor_configuration_repository::SavedFloorConfiguration;
use factory_application::use_cases::commands::floor_configuration::import_first_configuration::ImportFirstConfigurationError;
use factory_application::use_cases::processes::start_up::start_up_process_error::StartUpProcessError;
use factory_application::use_cases::processes::start_up::stored_or_imported_configuration::stored_or_imported_configuration;
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::line::Line;
use factory_floor_configuration_document::json_document::document_of;
use factory_floor_configuration_document::yaml_document::floor_configuration_in_yaml;
use factory_gitlab::GitlabClient;
use factory_host::factory_yaml_file::{FactoryYamlFile, load_floor_configuration};
use factory_host::system_clock::SystemClock;
use factory_host::system_pause::SystemPause;
use factory_interface::http::app_state::AppState;
use factory_interface::http::router::router;
use factory_postgres::StoreError;
use factory_postgres::postgres_repositories::PostgresRepositories;
use factory_postgres::repositories::floor_configuration;
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::captured_log::CapturedLog;
use crate::test_database::TestDatabase;

/// Nothing listens on port 1.
const UNREACHABLE_GITLAB_URL: &str = "http://127.0.0.1:1";
const FLOOR_CONFIGURATION_ROUTE: &str = "/api/floor-configuration";
const FLOOR_PLAN_ROUTE: &str = "/api/floor-configuration?only=floor-plan";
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
) -> Result<ConfigurationInForce, StartUpProcessError> {
    stored_or_imported_configuration(
        &FactoryYamlFile { path: file_path },
        &PostgresRepositories::new(pool.clone()),
    )
    .await
}

/// The routes as they are after a start on this database, with a GitLab nobody answers for.
async fn started_app(test_database: &TestDatabase) -> Router {
    configuration_at_start(&test_database.pool, repository_file())
        .await
        .unwrap();
    app_on(test_database)
}

/// The routes on this database as it is, even without a configuration.
fn app_on(test_database: &TestDatabase) -> Router {
    let token: &str = "no-token";
    router(AppState {
        floor_configurations: Arc::new(PostgresRepositories::new(test_database.pool.clone())),
        copy_of_gitlab_repositories: PostgresRepositories::of_copy_of_gitlab(
            test_database.pool.clone(),
        ),
        gitlab_reader: Some(Arc::new(
            GitlabClient::new(UNREACHABLE_GITLAB_URL, token).unwrap(),
        )),
        clock: Arc::new(SystemClock),
        pause: Arc::new(SystemPause),
        performed_sync_run: Arc::default(),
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
    let request: Request<Body> = Request::put(FLOOR_CONFIGURATION_ROUTE)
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
    let test_database: TestDatabase = TestDatabase::create().await;
    let newest_configuration: Result<Option<SavedFloorConfiguration>, StoreError> =
        floor_configuration::newest(&test_database.pool).await;
    assert_eq!(newest_configuration.unwrap(), None);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn what_needs_a_configuration_is_not_found_before_the_first_one() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = app_on(&test_database);
    for route_path in [FLOOR_CONFIGURATION_ROUTE, FLOOR_PLAN_ROUTE, "/api/floor"] {
        let (status, body): (StatusCode, Value) = get(&app, route_path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{route_path}");
        assert_eq!(body["error_message"], "There is no configuration yet.");
    }
    test_database.drop_schema().await;
}

#[tokio::test]
async fn saving_before_the_first_configuration_is_refused_as_a_conflict_and_stores_nothing() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = app_on(&test_database);
    let (status, body): (StatusCode, Value) =
        put_document(&app, document_of(&repository_configuration())).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(
        body,
        serde_json::json!({ "error_message": "There is no configuration yet." })
    );
    assert_eq!(saved_configuration_count(&test_database).await, 0);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_faulty_configuration_is_refused_for_its_faults_before_the_first_one_too() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = app_on(&test_database);
    let (status, _): (StatusCode, Value) = put_document(&app, faulty_document()).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn no_sync_run_starts_before_the_first_configuration() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = app_on(&test_database);
    let request: Request<Body> = Request::post("/api/sync-runs").body(Body::empty()).unwrap();
    let (status, _): (StatusCode, String) = text_answer(&app, request).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (_, sync_runs): (StatusCode, Value) = get(&app, "/api/sync-runs").await;
    assert_eq!(sync_runs, serde_json::json!([]));
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_newest_configuration_is_the_one_saved_last() {
    let test_database: TestDatabase = TestDatabase::create().await;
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
    let test_database: TestDatabase = TestDatabase::create().await;
    let document_with_keys_out_of_order: &str = r#"{"lines": {"zeta": 1, "alpha": 2}}"#;
    floor_configuration::save(&test_database.pool, document_with_keys_out_of_order)
        .await
        .unwrap();
    let stored_document: String =
        sqlx::query_scalar("SELECT document::text FROM floor_configuration")
            .fetch_one(&test_database.pool)
            .await
            .unwrap();
    assert_eq!(stored_document, document_with_keys_out_of_order);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn saving_a_configuration_keeps_the_earlier_ones() {
    let test_database: TestDatabase = TestDatabase::create().await;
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
    let test_database: TestDatabase = TestDatabase::create().await;
    let _app: Router = started_app(&test_database).await;
    let newest_configuration: SavedFloorConfiguration =
        floor_configuration::newest(&test_database.pool)
            .await
            .unwrap()
            .unwrap();
    assert_eq!(
        newest_configuration.floor_configuration.unwrap(),
        repository_configuration()
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_later_start_uses_the_stored_configuration_without_reading_the_file() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let pool: &PgPool = &test_database.pool;
    let stored_floor_configuration: FloorConfiguration = configuration_naming_development("Stored");
    floor_configuration::save(pool, &document_of(&stored_floor_configuration))
        .await
        .unwrap();
    let missing_file: PathBuf = PathBuf::from("does-not-exist.yaml");
    let configuration_in_force: ConfigurationInForce =
        configuration_at_start(pool, missing_file).await.unwrap();
    assert_eq!(
        configuration_in_force.floor_configuration,
        stored_floor_configuration
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_first_start_without_a_file_to_import_stops_with_nothing_stored() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let missing_file: PathBuf = PathBuf::from("does-not-exist.yaml");
    let configuration_in_force: Result<ConfigurationInForce, StartUpProcessError> =
        configuration_at_start(&test_database.pool, missing_file).await;
    assert!(matches!(
        configuration_in_force,
        Err(StartUpProcessError::FirstConfiguration(
            ImportFirstConfigurationError::File(_)
        ))
    ));
    assert_eq!(saved_configuration_count(&test_database).await, 0);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_configuration_as_written_is_saved_back_unchanged() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = started_app(&test_database).await;
    let request: Request<Body> = Request::get(FLOOR_CONFIGURATION_ROUTE)
        .body(Body::empty())
        .unwrap();
    let (_, read_body): (StatusCode, String) = text_answer(&app, request).await;
    let request: Request<Body> = Request::put(FLOOR_CONFIGURATION_ROUTE)
        .body(Body::from(read_body.clone()))
        .unwrap();
    let (status, saved_body): (StatusCode, String) = text_answer(&app, request).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(saved_body, read_body);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_saved_configuration_is_answered_as_written() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = started_app(&test_database).await;
    let document: String = document_of(&configuration_naming_development("Renamed"));
    let (_, saved_answer): (StatusCode, Value) = put_document(&app, document.clone()).await;
    let sent_configuration: Value = serde_json::from_str(&document).unwrap();
    assert_eq!(saved_answer, sent_configuration);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_floor_no_longer_shows_a_line_once_a_configuration_without_it_is_saved() {
    let test_database: TestDatabase = TestDatabase::create().await;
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
    let test_database: TestDatabase = TestDatabase::create().await;
    let first_app: Router = started_app(&test_database).await;
    let document: String = document_of(&configuration_naming_development("Renamed"));
    put_document(&first_app, document).await;
    let second_app: Router = started_app(&test_database).await;
    let (_, floor_plan): (StatusCode, Value) = get(&second_app, FLOOR_PLAN_ROUTE).await;
    assert_eq!(
        floor_plan["lines"][DEVELOPMENT_LINE_INDEX]["name"],
        "Renamed"
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_refused_configuration_is_answered_with_its_faults() {
    let test_database: TestDatabase = TestDatabase::create().await;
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
    let test_database: TestDatabase = TestDatabase::create().await;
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
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = started_app(&test_database).await;
    let (_, configuration_before): (StatusCode, Value) = get(&app, FLOOR_PLAN_ROUTE).await;
    put_document(&app, faulty_document()).await;
    let (_, configuration_after): (StatusCode, Value) = get(&app, FLOOR_PLAN_ROUTE).await;
    assert_eq!(configuration_after, configuration_before);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_body_without_the_shape_of_a_configuration_is_refused_at_the_wrong_field() {
    let test_database: TestDatabase = TestDatabase::create().await;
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
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = started_app(&test_database).await;
    let captured_log: CapturedLog = CapturedLog::start();
    put_document(&app, faulty_document()).await;
    let log: String = captured_log.text();
    assert!(
        log.contains("PUT /api/floor-configuration: checking the configuration to save, not saved: lines.development.steps[1].place_count: step `Review`"),
        "{log}"
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_exported_yaml_read_back_gives_the_configuration_in_force() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = started_app(&test_database).await;
    let name_that_yaml_must_quote: &str = "Renamed: \"now\"";
    let floor_configuration: FloorConfiguration =
        configuration_naming_development(name_that_yaml_must_quote);
    put_document(&app, document_of(&floor_configuration)).await;
    let request: Request<Body> = Request::get(FLOOR_CONFIGURATION_ROUTE)
        .header(ACCEPT, "application/yaml")
        .body(Body::empty())
        .unwrap();
    let (status, yaml_text): (StatusCode, String) = text_answer(&app, request).await;
    assert_eq!(status, StatusCode::OK);
    let exported_floor_configuration: FloorConfiguration =
        floor_configuration_in_yaml(&yaml_text).unwrap();
    assert_eq!(exported_floor_configuration, floor_configuration);
    test_database.drop_schema().await;
}
