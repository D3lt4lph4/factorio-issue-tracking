//! The floor configuration in a real Postgres: saved and loaded, imported at start-up, read, replaced and exported through the routes.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set.

#[path = "../../gitlab/tests/captured_log/captured_log.rs"]
mod captured_log;
#[path = "test_database/test_database.rs"]
mod test_database;

use std::path::{Path, PathBuf};

use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::{Request, Response, StatusCode};
use factory_api::CheckedConfiguration;
use factory_api::{
    AppState, ConfigurationInForce, StartUpConfigurationError, router,
    stored_or_imported_configuration,
};
use factory_config::WrittenLine;
use factory_config::{
    WrittenFactory, WrittenFloorConfiguration, document_of, load_written_floor_configuration,
    written_in_document,
};
use factory_domain::sync_run::SyncRun;
use factory_gitlab::GitlabClient;
use factory_store::floor_configuration::SavedFloorConfiguration;
use factory_store::{StoreError, floor_configuration};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::captured_log::CapturedLog;
use crate::test_database::TestDatabase;

/// Nothing listens on port 1.
const UNREACHABLE_GITLAB_URL: &str = "http://127.0.0.1:1";
const WRITTEN_ROUTE: &str = "/api/floor-configuration/written";
/// The places in `factory.yaml`: the development line, its review step, and the factory added by
/// `configuration_with_flows_on_a_line`.
const DEVELOPMENT_LINE_INDEX: usize = 3;
const REVIEW_STEP_INDEX: usize = 1;
const ADDED_FACTORY_INDEX: usize = 1;
/// One step place too few: the fault the checks find in `faulty_document`.
const NO_PLACE_COUNT: u32 = 0;

fn repository_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml")
}

fn repository_configuration() -> WrittenFloorConfiguration {
    load_written_floor_configuration(&repository_file()).unwrap()
}

/// The repository's configuration with its development line named `line_name`.
fn configuration_naming_development(line_name: &str) -> WrittenFloorConfiguration {
    let mut written_floor_configuration: WrittenFloorConfiguration = repository_configuration();
    written_floor_configuration.lines["development"].name = line_name.to_string();
    written_floor_configuration
}

/// A configuration that an earlier version could have saved and that the checks refuse: a step without a place.
fn faulty_document() -> String {
    let mut written_floor_configuration: WrittenFloorConfiguration = repository_configuration();
    written_floor_configuration.lines["development"].steps[REVIEW_STEP_INDEX].place_count =
        NO_PLACE_COUNT;
    document_of(&written_floor_configuration)
}

/// The repository's configuration as an earlier version stored it: the line `bugs` ships by train from a factory of its
/// own, and says itself that it flows up.
fn configuration_with_flows_on_a_line() -> WrittenFloorConfiguration {
    let mut written_floor_configuration: WrittenFloorConfiguration = repository_configuration();
    written_floor_configuration
        .written_factories
        .push(WrittenFactory {
            name: "Clients".to_string(),
            zone: "B1".to_string(),
            flows: None,
        });
    let written_bugs_line: &mut WrittenLine = &mut written_floor_configuration.lines["bugs"];
    written_bugs_line.factory_name = Some("Clients".to_string());
    written_bugs_line.ships_by = Some("train".to_string());
    written_bugs_line.flows = Some("up".to_string());
    written_bugs_line.feeds = None;
    written_bugs_line.ends_at = Some("answered".to_string());
    written_floor_configuration
}

/// The routes as they are after a start on this database, with a GitLab nobody answers for.
async fn started_app(test_database: &TestDatabase) -> Router {
    let checked_configuration: CheckedConfiguration =
        stored_or_imported_configuration(&test_database.pool, &repository_file())
            .await
            .unwrap();
    let token: &str = "no-token";
    router(AppState {
        configuration_in_force: ConfigurationInForce::new(checked_configuration),
        database: test_database.pool.clone(),
        gitlab_client: Some(GitlabClient::new(UNREACHABLE_GITLAB_URL, token).unwrap()),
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

/// The earliest first.
async fn saved_documents(test_database: &TestDatabase) -> Vec<String> {
    sqlx::query_scalar("SELECT document::text FROM floor_configuration ORDER BY id")
        .fetch_all(&test_database.pool)
        .await
        .unwrap()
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
        written_in_document(&newest_configuration.document).unwrap(),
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
    let missing_file: &Path = Path::new("does-not-exist.yaml");
    let checked_configuration: CheckedConfiguration =
        stored_or_imported_configuration(pool, missing_file)
            .await
            .unwrap();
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
    let missing_file: &Path = Path::new("does-not-exist.yaml");
    let checked_configuration: Result<CheckedConfiguration, StartUpConfigurationError> =
        stored_or_imported_configuration(&test_database.pool, missing_file).await;
    assert!(matches!(
        checked_configuration,
        Err(StartUpConfigurationError::Import(_))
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
async fn a_start_saves_a_configuration_with_flows_on_its_lines_again_with_them_on_its_factories() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let earlier_document: String = document_of(&configuration_with_flows_on_a_line());
    floor_configuration::save(pool, &earlier_document)
        .await
        .unwrap();
    let app: Router = started_app(&test_database).await;
    let (_, served_configuration): (StatusCode, Value) =
        get(&app, "/api/floor-configuration").await;
    assert_eq!(
        served_configuration["factories"][ADDED_FACTORY_INDEX]["flows"],
        "up"
    );
    let mut converted_configuration: WrittenFloorConfiguration =
        configuration_with_flows_on_a_line();
    converted_configuration.written_factories[ADDED_FACTORY_INDEX].flows = Some("up".to_string());
    converted_configuration.lines["bugs"].flows = None;
    assert_eq!(
        saved_documents(&test_database).await,
        [earlier_document, document_of(&converted_configuration)]
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_converted_configuration_is_not_saved_again_by_the_next_start() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let earlier_document: String = document_of(&configuration_with_flows_on_a_line());
    floor_configuration::save(&test_database.pool, &earlier_document)
        .await
        .unwrap();
    for _ in 0..2 {
        let _app: Router = started_app(&test_database).await;
    }
    let earlier_and_converted_configuration_count: i64 = 2;
    assert_eq!(
        saved_configuration_count(&test_database).await,
        earlier_and_converted_configuration_count
    );
    test_database.drop_schema().await;
}

/// As an earlier version could have stored it, with a fault that has nothing to do with the direction: a step without a place.
fn faulty_document_with_flows_on_a_line() -> String {
    let mut written_floor_configuration: WrittenFloorConfiguration =
        configuration_with_flows_on_a_line();
    written_floor_configuration.lines["development"].steps[REVIEW_STEP_INDEX].place_count =
        NO_PLACE_COUNT;
    document_of(&written_floor_configuration)
}

#[tokio::test]
async fn a_faulty_configuration_with_flows_on_its_lines_is_served_converted_for_repair() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    floor_configuration::save(&test_database.pool, &faulty_document_with_flows_on_a_line())
        .await
        .unwrap();
    let app: Router = started_app(&test_database).await;
    let (_, body): (StatusCode, Value) = get(&app, WRITTEN_ROUTE).await;
    assert_eq!(
        body["written_floor_configuration"]["factories"][ADDED_FACTORY_INDEX]["flows"],
        "up"
    );
    let placed_faults: &Vec<Value> = body["placed_faults"].as_array().unwrap();
    assert_eq!(placed_faults.len(), 1, "{placed_faults:?}");
    assert_eq!(
        placed_faults[0]["place"],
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
async fn a_faulty_configuration_with_flows_on_its_lines_stays_stored_as_it_is() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let faulty_document: String = faulty_document_with_flows_on_a_line();
    floor_configuration::save(&test_database.pool, &faulty_document)
        .await
        .unwrap();
    let _app: Router = started_app(&test_database).await;
    assert_eq!(saved_documents(&test_database).await, [faulty_document]);
    test_database.drop_schema().await;
}

/// The repository's configuration as an earlier version stored it: with categories, the line `bugs` being only for the work
/// items of no other category. `category_of_technical` stands as it was written on the line `technical`.
fn document_with_categories(category_of_technical: Option<&str>) -> String {
    let mut document: Value = serde_json::to_value(repository_configuration()).unwrap();
    document
        .as_object_mut()
        .unwrap()
        .remove("main_label_priority");
    for (line_key, written_line) in document["lines"].as_object_mut().unwrap() {
        let written_line: &mut serde_json::Map<String, Value> =
            written_line.as_object_mut().unwrap();
        let main_label: Value = written_line.remove("main_label").unwrap();
        if line_key != "technical" {
            written_line.insert("category".to_string(), main_label);
        } else if let Some(category) = category_of_technical {
            written_line.insert("category".to_string(), category.into());
        }
    }
    document["lines"]["bugs"]["only"] = serde_json::json!({ "no_other_category": true });
    document.to_string()
}

#[tokio::test]
async fn a_configuration_with_categories_is_saved_again_once_with_main_labels() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let earlier_document: String = document_with_categories(Some("cat::technical"));
    floor_configuration::save(&test_database.pool, &earlier_document)
        .await
        .unwrap();
    for _ in 0..2 {
        let _app: Router = started_app(&test_database).await;
    }
    let saved_documents: Vec<String> = saved_documents(&test_database).await;
    let [first_document, converted_document]: &[String] = saved_documents.as_slice() else {
        panic!("two configurations are expected, not {saved_documents:?}");
    };
    assert_eq!(first_document, &earlier_document);
    let converted_configuration: WrittenFloorConfiguration =
        written_in_document(converted_document).unwrap();
    assert_eq!(
        converted_configuration.lines["development"]
            .main_label
            .as_deref(),
        Some("cat::development")
    );
    assert_eq!(
        converted_configuration
            .main_label_priority
            .last()
            .map(String::as_str),
        Some("cat::bug")
    );
    test_database.drop_schema().await;
}

/// The repository's configuration as the version before stored it: the same but for the names of two of its keys.
fn document_with_earlier_keys() -> String {
    document_of(&repository_configuration())
        .replace("\"place_count\"", "\"places\"")
        .replace("\"parked_tanks\"", "\"parked\"")
}

#[tokio::test]
async fn a_configuration_with_earlier_keys_is_saved_again_once_with_the_current_ones() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let earlier_document: String = document_with_earlier_keys();
    floor_configuration::save(&test_database.pool, &earlier_document)
        .await
        .unwrap();
    for _ in 0..2 {
        let _app: Router = started_app(&test_database).await;
    }
    assert_eq!(
        saved_documents(&test_database).await,
        [earlier_document, document_of(&repository_configuration())]
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_configuration_with_a_line_without_a_category_is_served_converted_for_repair() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let earlier_document: String = document_with_categories(None);
    floor_configuration::save(&test_database.pool, &earlier_document)
        .await
        .unwrap();
    let app: Router = started_app(&test_database).await;
    let (_, body): (StatusCode, Value) = get(&app, WRITTEN_ROUTE).await;
    assert_eq!(
        body["written_floor_configuration"]["lines"]["development"]["main_label"],
        "cat::development"
    );
    let placed_faults: &Vec<Value> = body["placed_faults"].as_array().unwrap();
    assert_eq!(placed_faults.len(), 1, "{placed_faults:?}");
    assert_eq!(
        placed_faults[0]["place"],
        serde_json::json!(["lines", "technical", "main_label"])
    );
    assert_eq!(saved_documents(&test_database).await, [earlier_document]);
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
        factory_store::sync_run::latest(&test_database.pool).await;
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
    let (_, floor_configuration): (StatusCode, Value) = get(&app, "/api/floor-configuration").await;
    assert_eq!(saved_answer, floor_configuration);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_floor_no_longer_shows_a_line_once_a_configuration_without_it_is_saved() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let app: Router = started_app(&test_database).await;
    let mut written_floor_configuration: WrittenFloorConfiguration = repository_configuration();
    written_floor_configuration.lines.shift_remove("bugs");
    let remaining_line_count: usize = written_floor_configuration.lines.len();
    put_document(&app, document_of(&written_floor_configuration)).await;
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
    let (_, floor_configuration): (StatusCode, Value) =
        get(&second_app, "/api/floor-configuration").await;
    assert_eq!(
        floor_configuration["lines"][DEVELOPMENT_LINE_INDEX]["name"],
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
    let written_floor_configuration: WrittenFloorConfiguration =
        configuration_naming_development(name_that_yaml_must_quote);
    put_document(&app, document_of(&written_floor_configuration)).await;
    let request: Request<Body> = Request::get("/api/floor-configuration/factory.yaml")
        .body(Body::empty())
        .unwrap();
    let (status, yaml_text): (StatusCode, String) = text_answer(&app, request).await;
    assert_eq!(status, StatusCode::OK);
    let exported_written_floor_configuration: WrittenFloorConfiguration =
        serde_yaml_ng::from_str(&yaml_text).unwrap();
    assert_eq!(
        exported_written_floor_configuration,
        written_floor_configuration
    );
    test_database.drop_schema().await;
}
