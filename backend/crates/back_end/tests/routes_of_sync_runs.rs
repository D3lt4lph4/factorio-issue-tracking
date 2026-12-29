//! What the routes of the sync runs answer, with a GitLab that never answers, so that a run lasts, and a real Postgres.
//! Each test fails unless `TEST_DATABASE_URL` names a Postgres server (see `test_database`).

#[path = "../../infrastructure/postgres/tests/test_database/test_database.rs"]
mod test_database;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::header::LOCATION;
use axum::http::{HeaderValue, Request, Response, StatusCode};
use factory_application::ports::gitlab::gitlab_read_error::GitlabReadError;
use factory_application::ports::gitlab::gitlab_reader::{GitlabReader, Issue};
use factory_domain::aggregates::synced_work_item::label_change::LabelChange;
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::what_to_read_from_gitlab::IssuesToRead;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use factory_floor_configuration_document::json_document::document_of;
use factory_host::factory_yaml_file::load_floor_configuration;
use factory_host::system_clock::SystemClock;
use factory_host::system_pause::SystemPause;
use factory_interface::http::app_state::AppState;
use factory_interface::http::router::router;
use factory_postgres::PgPool;
use factory_postgres::postgres_repositories::PostgresRepositories;
use factory_postgres::repositories::floor_configuration;
use futures::future::{BoxFuture, FutureExt};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

use crate::test_database::TestDatabase;

struct GitlabThatNeverAnswers;

impl GitlabReader for GitlabThatNeverAnswers {
    fn changed_issues<'a>(
        &'a self,
        _issues_to_read: &'a [IssuesToRead],
        _feature_source: &'a FeatureSourcePlan,
    ) -> BoxFuture<'a, Result<Vec<Issue>, GitlabReadError>> {
        futures::future::pending().boxed()
    }

    fn label_changes<'a>(
        &'a self,
        _work_item: &'a WorkItem,
    ) -> BoxFuture<'a, Result<Vec<LabelChange>, GitlabReadError>> {
        unimplemented!("no issue is ever read")
    }

    fn merge_requests<'a>(
        &'a self,
        _work_item: &'a WorkItem,
    ) -> BoxFuture<'a, Result<Vec<MergeRequest>, GitlabReadError>> {
        unimplemented!("no issue is ever read")
    }
}

/// The routes of a program that starts on this database, with the configuration of the repository.
async fn started_app(pool: &PgPool) -> Router {
    let file_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
    let document: String = document_of(&load_floor_configuration(&file_path).unwrap());
    floor_configuration::save(pool, &document).await.unwrap();
    router(AppState {
        floor_configurations: Arc::new(PostgresRepositories::new(pool.clone())),
        copy_of_gitlab_repositories: PostgresRepositories::of_copy_of_gitlab(pool.clone()),
        gitlab_reader: Some(Arc::new(GitlabThatNeverAnswers)),
        clock: Arc::new(SystemClock),
        pause: Arc::new(SystemPause),
        performed_sync_run: Arc::default(),
    })
}

struct Answer {
    status: StatusCode,
    location: Option<HeaderValue>,
    body: Value,
}

async fn answer_to(app: &Router, request: Request<Body>) -> Answer {
    let response: Response<Body> = app.clone().oneshot(request).await.unwrap();
    let status: StatusCode = response.status();
    let location: Option<HeaderValue> = response.headers().get(LOCATION).cloned();
    let body: Bytes = response.into_body().collect().await.unwrap().to_bytes();
    Answer {
        status,
        location,
        body: serde_json::from_slice(&body).unwrap(),
    }
}

async fn answer_to_start(app: &Router) -> Answer {
    let request: Request<Body> = Request::post("/api/sync-runs").body(Body::empty()).unwrap();
    answer_to(app, request).await
}

async fn answer_to_get(app: &Router, address: &str) -> Answer {
    let request: Request<Body> = Request::get(address).body(Body::empty()).unwrap();
    answer_to(app, request).await
}

#[tokio::test]
async fn a_started_sync_run_is_answered_as_created_with_its_address() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = started_app(&test_database.pool).await;
    let start_answer: Answer = answer_to_start(&app).await;
    assert_eq!(start_answer.status, StatusCode::CREATED);
    assert_eq!(start_answer.body["state"], "running");
    let address: String = format!("/api/sync-runs/{}", start_answer.body["id"]);
    assert_eq!(start_answer.location.unwrap(), address.as_str());
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_started_sync_run_is_found_at_its_address() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = started_app(&test_database.pool).await;
    let start_answer: Answer = answer_to_start(&app).await;
    let address: HeaderValue = start_answer.location.unwrap();
    let read_answer: Answer = answer_to_get(&app, address.to_str().unwrap()).await;
    assert_eq!(read_answer.status, StatusCode::OK);
    assert_eq!(read_answer.body, start_answer.body);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_start_is_refused_with_the_run_that_the_program_performs() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = started_app(&test_database.pool).await;
    let running_sync_run: Value = answer_to_start(&app).await.body;
    let refusal: Answer = answer_to_start(&app).await;
    assert_eq!(refusal.status, StatusCode::CONFLICT);
    assert_eq!(refusal.location, None);
    assert_eq!(refusal.body["running_sync_run"], running_sync_run);
    assert_eq!(
        refusal.body["error_message"],
        "A sync run is already running."
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_sync_run_that_never_started_is_not_found() {
    let test_database: TestDatabase = TestDatabase::create().await;
    let app: Router = started_app(&test_database.pool).await;
    let answer: Answer = answer_to_get(&app, "/api/sync-runs/1").await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    assert_eq!(answer.body["error_message"], "There is no such sync run.");
    test_database.drop_schema().await;
}
