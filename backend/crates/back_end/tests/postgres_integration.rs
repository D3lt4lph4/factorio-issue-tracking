//! Runs the store queries, the sample seeding, the sync with the Postgres implementation, `/api/floor` and `GET /api/sync` against a real Postgres.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set, for example
//! `postgres://postgres:test@localhost:5544/postgres`. Every test works in its own schema, dropped at the end.

#[path = "../../infrastructure/postgres/tests/test_database/stored_floor.rs"]
mod stored_floor;
#[path = "../../infrastructure/postgres/tests/test_database/test_database.rs"]
mod test_database;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::{Request, Response, StatusCode};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use factory_application::configuration_in_force::{CheckedConfiguration, ConfigurationInForce};
use factory_application::ports::gitlab::gitlab_read_error::GitlabReadError;
use factory_application::ports::gitlab::gitlab_reader::{GitlabReader, Issue};
use factory_application::ports::repositories::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use factory_application::ports::repositories::copy_of_gitlab_transaction::CopyOfGitlabTransaction;
use factory_application::ports::repositories::floor_configuration_repository::SavedFloorConfiguration;
use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_application::ports::repositories::sync_run_repository::SyncRunStart;
use factory_application::ports::repositories::synced_work_item_repository::SyncedWorkItemRepository;
use factory_application::use_cases::commands::copy_of_gitlab::fill_with_sample_work_items::{
    PortsOfSampleWorkItems, fill_with_sample_work_items,
};
use factory_application::use_cases::commands::copy_of_gitlab::save_synced_work_item::save_synced_work_item;
use factory_application::use_cases::commands::sync_runs::start_sync_run::{
    AskedSyncRun, start_sync_run,
};
use factory_application::use_cases::processes::perform_sync_run::perform_sync_run;
use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::feature::feature_state::FeatureState;
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use factory_domain::aggregates::sync_run::sync_state::SyncState;
use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use factory_domain::aggregates::synced_work_item::iteration::Iteration;
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::checks_of_configuration::validate_floor_configuration::validate_floor_configuration;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::ReadingOfWorkItem;
use factory_domain::computed::copying_from_gitlab::synced_work_item_once_saved::synced_work_item_once_saved;
use factory_domain::computed::copying_from_gitlab::what_to_read_from_gitlab::IssuesToRead;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use factory_domain::computed::synced_floor::SyncedFloor;
use factory_domain::computed::synced_floor::label_change_of_work_item::LabelChangeOfWorkItem;
use factory_domain::computed::synced_floor::merge_request_of_work_item::MergeRequestOfWorkItem;
use factory_domain::label::Label;
use factory_floor_configuration_document::json_document::{
    document_of, floor_configuration_in_document,
};
use factory_host::factory_yaml_file::load_floor_configuration;
use factory_host::system_clock::SystemClock;
use factory_interface::http::app_state::AppState;
use factory_interface::http::router::router;
use factory_postgres::StoreError;
use factory_postgres::postgres_repositories::PostgresRepositories;
use factory_postgres::{PgPool, gitlab_scope_part, sync_run, synced_work_item, work_item};
use factory_sample::SampleScenario;
use futures::future::{BoxFuture, FutureExt};
use http_body_util::BodyExt;
use serde_json::Value;
use tokio::sync::Barrier;
use tokio::task::JoinHandle;
use tower::ServiceExt;

use crate::stored_floor::stored_floor;
use crate::test_database::TestDatabase;

const WORK_ITEM_ID: i64 = 7;
/// The number under which the served configuration was saved: nothing here depends on it.
const ANY_SAVED_ID: i64 = 1;
/// What a run that fails says went wrong.
const FAILURE_MESSAGE: &str = "boom";
/// The places in `factory.yaml` of the first of the lines that feed and of the line that releases.
const FUNCTIONAL_LINE_INDEX: usize = 0;
const DEVELOPMENT_LINE_INDEX: usize = 3;

fn repository_configuration() -> FloorConfiguration {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
    load_floor_configuration(&path).unwrap()
}

/// 9:00 UTC on that day of December 2026.
fn december(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, 9, 0, 0).unwrap()
}

fn work_item_of(id: i64) -> WorkItem {
    WorkItem {
        id,
        iid: id,
        project_path: "example-group/connectors".to_string(),
        title: format!("TASK-{id} Something"),
        description: Some("A description".to_string()),
        state: "opened".to_string(),
        web_url: format!("https://gitlab.example/issues/{id}"),
        assignees: vec!["user-a".to_string(), "user-b".to_string()],
        iteration: Some(Iteration {
            title: "Sprint 1".to_string(),
            start_date: NaiveDate::from_ymd_opt(2026, 12, 1),
            due_date: NaiveDate::from_ymd_opt(2026, 12, 14),
        }),
        start_date: None,
        due_date: NaiveDate::from_ymd_opt(2027, 1, 1),
        created_at: december(1),
        updated_at: december(2),
        closed_at: None,
        labels: vec![Label::from("cat::development"), Label::from("dev::doing")],
        created_by_email: false,
    }
}

fn reading_of(id: i64) -> ReadingOfWorkItem {
    ReadingOfWorkItem {
        work_item: work_item_of(id),
        features: vec![Feature {
            id: "41".to_string(),
            title: "Billing".to_string(),
            web_url: Some("https://gitlab.example/epics/41".to_string()),
            state: None,
        }],
        label_changes: vec![LabelChange {
            label: Label::from("dev::doing"),
            action: LabelAction::Added,
            changed_at: december(3),
        }],
        merge_requests: vec![MergeRequest {
            id: id + 1000,
            iid: id + 5,
            repository: "example-group/api".to_string(),
            title: "A merge request".to_string(),
            state: "opened".to_string(),
            web_url: "https://gitlab.example/mr/5".to_string(),
            reviewers: vec!["user-a".to_string(), "user-b".to_string()],
            created_at: december(3),
            updated_at: december(4),
            merged_at: None,
        }],
    }
}

/// Saves each in turn, as a sync run does.
async fn save_all(test_database: &TestDatabase, readings_of_work_items: &[ReadingOfWorkItem]) {
    let postgres_repositories: PostgresRepositories =
        PostgresRepositories::new(test_database.pool.clone());
    for reading_of_work_item in readings_of_work_items {
        save_synced_work_item(&postgres_repositories, reading_of_work_item)
            .await
            .unwrap();
    }
}

/// Saves `WORK_ITEM_ID` that many times and checks that it is loaded as it was saved.
async fn assert_comes_back_unchanged_after_saves(test_database: &TestDatabase, save_count: usize) {
    let reading_of_work_item: ReadingOfWorkItem = reading_of(WORK_ITEM_ID);
    for _ in 0..save_count {
        save_all(test_database, std::slice::from_ref(&reading_of_work_item)).await;
    }

    let stored_synced_work_items: Vec<SyncedWorkItem> =
        synced_work_item::all(&test_database.pool).await.unwrap();
    assert_eq!(
        stored_synced_work_items,
        [SyncedWorkItem {
            work_item: reading_of_work_item.work_item,
            label_changes: reading_of_work_item.label_changes,
            merge_requests: reading_of_work_item.merge_requests,
            feature_memberships: vec![FeatureMembership {
                feature_id: "41".to_string()
            }],
        }]
    );
}

#[tokio::test]
async fn a_saved_work_item_comes_back_unchanged() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    assert_comes_back_unchanged_after_saves(&test_database, 1).await;
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_work_item_saved_twice_comes_back_unchanged() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let save_count: usize = 2;
    assert_comes_back_unchanged_after_saves(&test_database, save_count).await;
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_saved_work_item_comes_back_in_its_feature() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    save_all(&test_database, &[reading_of(WORK_ITEM_ID)]).await;

    let synced_floor: SyncedFloor = stored_floor(&test_database.pool).await;
    assert_eq!(synced_floor.features[0].title, "Billing");
    assert_eq!(
        synced_floor.feature_memberships[0].work_item_id,
        WORK_ITEM_ID
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn saving_a_work_item_again_adds_no_duplicate() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    save_all(
        &test_database,
        &[reading_of(WORK_ITEM_ID), reading_of(WORK_ITEM_ID)],
    )
    .await;

    assert_eq!(work_item::count(&test_database.pool).await.unwrap(), 1);
    let synced_floor: SyncedFloor = stored_floor(&test_database.pool).await;
    assert_eq!(synced_floor.features.len(), 1);
    assert_eq!(synced_floor.feature_memberships.len(), 1);
    test_database.drop_schema().await;
}

/// `WORK_ITEM_ID` after it was renamed, left its feature and lost its label.
fn changed_reading() -> ReadingOfWorkItem {
    let mut reading_of_work_item: ReadingOfWorkItem = reading_of(WORK_ITEM_ID);
    reading_of_work_item.work_item.title = "TASK-7 Renamed".to_string();
    reading_of_work_item.features.clear();
    reading_of_work_item.label_changes.push(LabelChange {
        label: Label::from("dev::doing"),
        action: LabelAction::Removed,
        changed_at: december(5),
    });
    reading_of_work_item
}

/// Saves `WORK_ITEM_ID`, then the same work item changed, and loads the floor.
async fn floor_after_saving_a_change(test_database: &TestDatabase) -> SyncedFloor {
    save_all(
        test_database,
        &[reading_of(WORK_ITEM_ID), changed_reading()],
    )
    .await;
    stored_floor(&test_database.pool).await
}

#[tokio::test]
async fn saving_a_changed_work_item_replaces_its_title() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let synced_floor: SyncedFloor = floor_after_saving_a_change(&test_database).await;
    assert_eq!(synced_floor.work_items[0].title, "TASK-7 Renamed");
    test_database.drop_schema().await;
}

#[tokio::test]
async fn saving_a_work_item_that_left_its_feature_removes_it_from_the_feature() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let synced_floor: SyncedFloor = floor_after_saving_a_change(&test_database).await;
    assert!(synced_floor.feature_memberships.is_empty());
    test_database.drop_schema().await;
}

#[tokio::test]
async fn saving_a_changed_work_item_keeps_its_history() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let synced_floor: SyncedFloor = floor_after_saving_a_change(&test_database).await;
    assert_eq!(synced_floor.label_changes.len(), 2);
    assert_eq!(
        synced_floor.label_changes[1].label_change.action,
        LabelAction::Removed
    );
    test_database.drop_schema().await;
}

/// `WORK_ITEM_ID` once it also got this label.
fn reading_with_added_label(label: &str) -> ReadingOfWorkItem {
    let mut reading_of_work_item: ReadingOfWorkItem = reading_of(WORK_ITEM_ID);
    reading_of_work_item.label_changes.push(LabelChange {
        label: Label::from(label),
        action: LabelAction::Added,
        changed_at: december(5),
    });
    reading_of_work_item
}

#[tokio::test]
async fn a_save_that_comes_during_another_of_the_same_work_item_keeps_the_label_change_that_one_adds()
 {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    save_all(&test_database, &[reading_of(WORK_ITEM_ID)]).await;
    let postgres_repositories: PostgresRepositories = PostgresRepositories::new(pool.clone());
    let mut transaction: Box<dyn CopyOfGitlabTransaction + '_> =
        postgres_repositories.begin_transaction().await.unwrap();
    let known_synced_work_item: Option<SyncedWorkItem> =
        transaction.synced_work_item(WORK_ITEM_ID).await.unwrap();

    let other_repositories: PostgresRepositories = PostgresRepositories::new(pool.clone());
    let other_save: JoinHandle<Result<(), RepositoryError>> = tokio::spawn(async move {
        save_synced_work_item(
            &other_repositories,
            &reading_with_added_label("dev::review"),
        )
        .await
    });
    // Long enough for a save that would not wait to be over.
    tokio::time::sleep(Duration::from_millis(500)).await;

    transaction
        .save_synced_work_item(&synced_work_item_once_saved(
            known_synced_work_item,
            &reading_with_added_label("dev::test"),
        ))
        .await
        .unwrap();
    transaction.commit().await.unwrap();
    other_save.await.unwrap().unwrap();
    let synced_floor: SyncedFloor = stored_floor(pool).await;
    let labels: Vec<&str> = synced_floor
        .label_changes
        .iter()
        .map(|label_change_of_work_item: &LabelChangeOfWorkItem| {
            label_change_of_work_item.label_change.label.as_str()
        })
        .collect();
    assert_eq!(labels, ["dev::doing", "dev::test", "dev::review"]);
    test_database.drop_schema().await;
}

const OTHER_WORK_ITEM_ID: i64 = 8;

/// The merge request linked to `WORK_ITEM_ID` and to `OTHER_WORK_ITEM_ID`, as it was when that one of the two was read.
fn reading_with_shared_merge_request(work_item_id: i64, state: &str) -> ReadingOfWorkItem {
    let shared_merge_request: MergeRequest = MergeRequest {
        state: state.to_string(),
        ..reading_of(WORK_ITEM_ID).merge_requests.remove(0)
    };
    ReadingOfWorkItem {
        merge_requests: vec![shared_merge_request],
        ..reading_of(work_item_id)
    }
}

/// The state of every merge request kept, with the work item that holds it.
async fn work_items_and_merge_request_states(test_database: &TestDatabase) -> Vec<(i64, String)> {
    stored_floor(&test_database.pool)
        .await
        .merge_requests
        .into_iter()
        .map(|merge_request_of_work_item: MergeRequestOfWorkItem| {
            (
                merge_request_of_work_item.work_item_id,
                merge_request_of_work_item.merge_request.state,
            )
        })
        .collect()
}

#[tokio::test]
async fn a_merge_request_linked_to_two_work_items_is_kept_with_each() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    save_all(
        &test_database,
        &[
            reading_with_shared_merge_request(WORK_ITEM_ID, "opened"),
            reading_with_shared_merge_request(OTHER_WORK_ITEM_ID, "opened"),
        ],
    )
    .await;
    assert_eq!(
        work_items_and_merge_request_states(&test_database).await,
        [
            (WORK_ITEM_ID, "opened".to_string()),
            (OTHER_WORK_ITEM_ID, "opened".to_string())
        ]
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn saving_a_work_item_leaves_the_merge_request_another_holds_as_it_was() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    save_all(
        &test_database,
        &[
            reading_with_shared_merge_request(WORK_ITEM_ID, "opened"),
            reading_with_shared_merge_request(OTHER_WORK_ITEM_ID, "opened"),
            reading_with_shared_merge_request(OTHER_WORK_ITEM_ID, "merged"),
        ],
    )
    .await;
    assert_eq!(
        work_items_and_merge_request_states(&test_database).await,
        [
            (WORK_ITEM_ID, "opened".to_string()),
            (OTHER_WORK_ITEM_ID, "merged".to_string())
        ]
    );
    test_database.drop_schema().await;
}

/// Starts a run, which none already running must prevent.
async fn started_sync_run(pool: &PgPool) -> SyncRun {
    match sync_run::start(pool).await.unwrap() {
        SyncRunStart::Started(sync_run) => sync_run,
        SyncRunStart::AlreadyRunning(_) => panic!("a new run starts once none runs"),
    }
}

#[tokio::test]
async fn a_database_never_synced_has_no_sync_run() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    assert_eq!(sync_run::latest(pool).await.unwrap(), None);
    assert_eq!(sync_run::last_succeeded(pool).await.unwrap(), None);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn only_one_sync_run_runs_at_a_time() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let running_sync_run: SyncRun = started_sync_run(pool).await;
    assert_eq!(running_sync_run.state, SyncState::Running);
    let SyncRunStart::AlreadyRunning(reported_sync_run): SyncRunStart =
        sync_run::start(pool).await.unwrap()
    else {
        panic!("the second run must not start");
    };
    assert_eq!(reported_sync_run.id, running_sync_run.id);
    test_database.drop_schema().await;
}

/// Asks for a sync run from a task of its own, once the other task is ready too.
fn start_with_another(pool: &PgPool, both_are_ready: &Arc<Barrier>) -> JoinHandle<SyncRunStart> {
    let pool: PgPool = pool.clone();
    let both_are_ready: Arc<Barrier> = both_are_ready.clone();
    tokio::spawn(async move {
        both_are_ready.wait().await;
        sync_run::start(&pool).await.unwrap()
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn of_two_starts_at_the_same_moment_one_starts_and_the_other_sees_it_running() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let both_are_ready: Arc<Barrier> = Arc::new(Barrier::new(2));
    let one_task: JoinHandle<SyncRunStart> =
        start_with_another(&test_database.pool, &both_are_ready);
    let other_task: JoinHandle<SyncRunStart> =
        start_with_another(&test_database.pool, &both_are_ready);
    match (one_task.await.unwrap(), other_task.await.unwrap()) {
        (SyncRunStart::Started(started), SyncRunStart::AlreadyRunning(seen_running))
        | (SyncRunStart::AlreadyRunning(seen_running), SyncRunStart::Started(started)) => {
            assert_eq!(seen_running, started);
        }
        both_starts => panic!("one starts and the other sees it running, not {both_starts:?}"),
    }
    test_database.drop_schema().await;
}

/// Makes this run end right after the database refused another because of it, before anyone can read it as running.
async fn end_when_it_refuses_another(pool: &PgPool, sync_run_id: i64) {
    for statement in [
        format!(
            "CREATE FUNCTION end_refusing_sync_run() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
                 UPDATE sync_run SET state = 'succeeded', finished_at = now() WHERE id = {sync_run_id};
                 RETURN NULL;
             END $$"
        ),
        // Of the statement, not of a row: it runs too when the insert is refused.
        "CREATE TRIGGER end_refusing_sync_run AFTER INSERT ON sync_run
             FOR EACH STATEMENT EXECUTE FUNCTION end_refusing_sync_run()"
            .to_string(),
    ] {
        sqlx::query(&statement).execute(pool).await.unwrap();
    }
}

#[tokio::test]
async fn a_start_refused_by_a_run_that_ends_at_that_moment_starts_a_run() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let ending_sync_run: SyncRun = started_sync_run(pool).await;
    end_when_it_refuses_another(pool, ending_sync_run.id).await;
    let new_sync_run: SyncRun = started_sync_run(pool).await;
    assert_ne!(new_sync_run.id, ending_sync_run.id);
    assert_eq!(new_sync_run.state, SyncState::Running);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_sync_run_that_succeeds_is_finished_with_its_counts() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let started_sync_run: SyncRun = started_sync_run(pool).await;
    let sync_counts: SyncCounts = SyncCounts {
        work_item_count: 2,
        label_change_count: 5,
        merge_request_count: 1,
    };
    let succeeded_sync_run: SyncRun =
        sync_run::finish_succeeded(pool, started_sync_run.id, sync_counts)
            .await
            .unwrap();
    assert_eq!(succeeded_sync_run.state, SyncState::Succeeded);
    assert_eq!(succeeded_sync_run.counts, Some(sync_counts));
    assert!(succeeded_sync_run.finished_at.is_some());
    test_database.drop_schema().await;
}

/// Starts a first run that succeeds, then a second that fails with `FAILURE_MESSAGE`.
async fn succeeded_then_failed_sync_runs(pool: &PgPool) -> [SyncRun; 2] {
    let first_sync_run: SyncRun = started_sync_run(pool).await;
    let succeeded_sync_run: SyncRun =
        sync_run::finish_succeeded(pool, first_sync_run.id, SyncCounts::default())
            .await
            .unwrap();
    let second_sync_run: SyncRun = started_sync_run(pool).await;
    let failed_sync_run: SyncRun =
        sync_run::finish_failed(pool, second_sync_run.id, FAILURE_MESSAGE)
            .await
            .unwrap();
    [succeeded_sync_run, failed_sync_run]
}

#[tokio::test]
async fn a_sync_run_that_fails_is_the_latest_with_its_message() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let [_, failed_sync_run]: [SyncRun; 2] = succeeded_then_failed_sync_runs(pool).await;
    assert_eq!(failed_sync_run.state, SyncState::Failed);
    assert_eq!(
        failed_sync_run.error_message.as_deref(),
        Some(FAILURE_MESSAGE)
    );
    assert_eq!(
        sync_run::latest(pool).await.unwrap().unwrap().id,
        failed_sync_run.id
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_failed_sync_run_does_not_replace_the_last_that_succeeded() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let [succeeded_sync_run, _]: [SyncRun; 2] = succeeded_then_failed_sync_runs(pool).await;
    assert_eq!(
        sync_run::last_succeeded(pool).await.unwrap().unwrap().id,
        succeeded_sync_run.id
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_sync_run_left_running_by_a_stopped_process_becomes_failed() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let started_sync_run: SyncRun = started_sync_run(pool).await;
    sync_run::fail_interrupted(pool).await.unwrap();
    let interrupted_sync_run: SyncRun = sync_run::latest(pool).await.unwrap().unwrap();
    assert_eq!(interrupted_sync_run.id, started_sync_run.id);
    assert_eq!(interrupted_sync_run.state, SyncState::Failed);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_sync_status_of_a_database_never_synced_is_empty() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let sync_status: Value = get_json(&test_database, "/api/sync").await;
    assert_eq!(sync_status["latest_sync_run"], Value::Null);
    assert_eq!(sync_status["last_succeeded_sync_run"], Value::Null);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_sync_status_tells_the_latest_run_even_when_it_failed() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let [_, failed_sync_run]: [SyncRun; 2] =
        succeeded_then_failed_sync_runs(&test_database.pool).await;
    let sync_status: Value = get_json(&test_database, "/api/sync").await;
    assert_eq!(sync_status["latest_sync_run"]["id"], failed_sync_run.id);
    assert_eq!(sync_status["latest_sync_run"]["state"], "failed");
    assert_eq!(
        sync_status["latest_sync_run"]["error_message"],
        FAILURE_MESSAGE
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_sync_status_tells_the_last_run_that_succeeded() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let [succeeded_sync_run, _]: [SyncRun; 2] =
        succeeded_then_failed_sync_runs(&test_database.pool).await;
    let sync_status: Value = get_json(&test_database, "/api/sync").await;
    assert_eq!(
        sync_status["last_succeeded_sync_run"]["id"],
        succeeded_sync_run.id
    );
    assert_eq!(sync_status["last_succeeded_sync_run"]["state"], "succeeded");
    test_database.drop_schema().await;
}

fn example_group() -> GitlabScopePart {
    GitlabScopePart::Group {
        path: "example-group".to_string(),
    }
}

const TWO_ISSUE_IDS: [i64; 2] = [1, 2];

/// A GitLab with two fixed issues, to perform a real sync run against Postgres.
struct TwoIssues;

impl GitlabReader for TwoIssues {
    fn changed_issues<'a>(
        &'a self,
        _issues_to_read: &'a [IssuesToRead],
        _feature_source: &'a FeatureSourcePlan,
    ) -> BoxFuture<'a, Result<Vec<Issue>, GitlabReadError>> {
        async {
            Ok(TWO_ISSUE_IDS
                .map(|id: i64| Issue {
                    work_item: work_item_of(id),
                    features: vec![],
                })
                .to_vec())
        }
        .boxed()
    }

    fn label_changes<'a>(
        &'a self,
        work_item: &'a WorkItem,
    ) -> BoxFuture<'a, Result<Vec<LabelChange>, GitlabReadError>> {
        async { Ok(reading_of(work_item.id).label_changes) }.boxed()
    }

    fn merge_requests<'a>(
        &'a self,
        work_item: &'a WorkItem,
    ) -> BoxFuture<'a, Result<Vec<MergeRequest>, GitlabReadError>> {
        async { Ok(reading_of(work_item.id).merge_requests) }.boxed()
    }
}

/// Runs a sync of the two issues, with a configuration that names the example group only.
async fn sync_two_issues(pool: &PgPool) -> SyncRun {
    let example_group_scope: GitlabScope = GitlabScope {
        groups: vec!["example-group".to_string()],
        projects: vec![],
    };
    let floor_configuration: FloorConfiguration = FloorConfiguration {
        gitlab: example_group_scope,
        ..repository_configuration()
    };
    let copy_of_gitlab_repositories: CopyOfGitlabRepositories =
        PostgresRepositories::of_copy_of_gitlab(pool.clone());
    let AskedSyncRun {
        sync_run_start,
        sync_source,
    }: AskedSyncRun = start_sync_run(
        Some(Arc::new(TwoIssues)),
        &in_force(&floor_configuration),
        copy_of_gitlab_repositories.sync_runs.as_ref(),
    )
    .await
    .unwrap();
    let SyncRunStart::Started(sync_run): SyncRunStart = sync_run_start else {
        panic!("a new run starts once none runs");
    };
    perform_sync_run(&sync_source, &copy_of_gitlab_repositories, &sync_run)
        .await
        .unwrap()
}

/// This configuration in force, as if it had just been saved.
fn in_force(floor_configuration: &FloorConfiguration) -> ConfigurationInForce {
    let document: String = document_of(floor_configuration);
    ConfigurationInForce::new(CheckedConfiguration::of(SavedFloorConfiguration {
        id: ANY_SAVED_ID,
        saved_at: Utc::now(),
        floor_configuration: floor_configuration_in_document(&document),
        document,
    }))
}

#[tokio::test]
async fn a_sync_saves_in_postgres_as_many_work_items_as_it_counts() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let sync_run: SyncRun = sync_two_issues(&test_database.pool).await;
    assert_eq!(sync_run.state, SyncState::Succeeded);
    assert_eq!(
        sync_run.counts,
        Some(SyncCounts {
            work_item_count: 2,
            label_change_count: 2,
            merge_request_count: 2
        })
    );
    assert_eq!(work_item::count(&test_database.pool).await.unwrap(), 2);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_sync_that_succeeds_dates_the_reading_of_its_group_from_its_start() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let first_sync_run: SyncRun = sync_two_issues(pool).await;
    let last_read_at: Result<Option<DateTime<Utc>>, StoreError> =
        gitlab_scope_part::last_read_at(pool, &example_group()).await;
    assert_eq!(last_read_at.unwrap(), Some(first_sync_run.started_at));
    let second_sync_run: SyncRun = sync_two_issues(pool).await;
    let last_read_at: Result<Option<DateTime<Utc>>, StoreError> =
        gitlab_scope_part::last_read_at(pool, &example_group()).await;
    assert_eq!(last_read_at.unwrap(), Some(second_sync_run.started_at));
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_group_was_not_read_because_a_project_of_the_same_path_was() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let project_scope_part: GitlabScopePart = GitlabScopePart::Project {
        path: "example-group".to_string(),
    };
    gitlab_scope_part::save_last_read_at(pool, &project_scope_part, december(1))
        .await
        .unwrap();
    let last_read_at: Result<Option<DateTime<Utc>>, StoreError> =
        gitlab_scope_part::last_read_at(pool, &example_group()).await;
    assert_eq!(last_read_at.unwrap(), None);
    test_database.drop_schema().await;
}

async fn get_floor(test_database: &TestDatabase) -> Value {
    get_json(test_database, "/api/floor").await
}

async fn get_json(test_database: &TestDatabase, route_path: &str) -> Value {
    get_json_of(test_database, &repository_configuration(), route_path).await
}

async fn get_json_of(
    test_database: &TestDatabase,
    floor_configuration: &FloorConfiguration,
    route_path: &str,
) -> Value {
    let app: Router = router(AppState {
        configuration_in_force: in_force(floor_configuration),
        floor_configurations: Arc::new(PostgresRepositories::new(test_database.pool.clone())),
        copy_of_gitlab_repositories: PostgresRepositories::of_copy_of_gitlab(
            test_database.pool.clone(),
        ),
        gitlab_reader: None,
        clock: Arc::new(SystemClock),
    });
    let response: Response<Body> = app
        .oneshot(Request::get(route_path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body: Bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&body).unwrap()
}

#[tokio::test]
async fn an_empty_database_gives_a_floor_with_nothing_released() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_floor(&test_database).await;
    assert_eq!(floor["released_work_item_count"], 0);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn an_empty_database_still_shows_every_configured_line() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_floor(&test_database).await;
    assert_eq!(
        floor["line_floors"].as_array().unwrap().len(),
        repository_configuration().lines.len()
    );
    test_database.drop_schema().await;
}

/// Fills the database with the sample work items as of now, and returns how many were saved.
async fn fill_database_with_sample_work_items(test_database: &TestDatabase) -> usize {
    fill_with_sample_work_items(
        PortsOfSampleWorkItems {
            sample_work_items: &SampleScenario,
            synced_work_items: &PostgresRepositories::new(test_database.pool.clone()),
            clock: &SystemClock,
        },
        &validate_floor_configuration(&repository_configuration()).unwrap(),
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn the_sample_work_items_fill_an_empty_database() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    // The samples are many: the development storage alone holds forty.
    let less_than_the_sample_work_item_count: usize = 20;
    assert!(
        fill_database_with_sample_work_items(&test_database).await
            > less_than_the_sample_work_item_count
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_database_that_holds_work_items_gets_no_sample_work_item() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    fill_database_with_sample_work_items(&test_database).await;
    assert_eq!(
        fill_database_with_sample_work_items(&test_database).await,
        0
    );
    test_database.drop_schema().await;
}

/// The floor of the sample work items in a database that was empty.
async fn get_sample_floor(test_database: &TestDatabase) -> Value {
    fill_database_with_sample_work_items(test_database).await;
    get_floor(test_database).await
}

#[tokio::test]
async fn the_sample_floor_has_the_six_released_work_items_of_the_mockup() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_sample_floor(&test_database).await;
    assert_eq!(floor["released_work_item_count"], 6);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_released_work_items_of_the_sample_floor_are_all_of_the_development_line() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_sample_floor(&test_database).await;
    assert_eq!(
        floor["line_floors"][DEVELOPMENT_LINE_INDEX]["released_work_item_count"],
        6
    );
    assert_eq!(
        floor["line_floors"][FUNCTIONAL_LINE_INDEX]["released_work_item_count"],
        0
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_sample_floor_has_no_work_item_off_the_floor() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_sample_floor(&test_database).await;
    assert_eq!(floor["off_floor_work_item_count"], 0);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn two_sample_work_items_left_the_functional_line_by_its_first_exit() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_sample_floor(&test_database).await;
    assert_eq!(
        floor["line_floors"][FUNCTIONAL_LINE_INDEX]["exit_counts"][0]["work_item_count"],
        2
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_sample_floor_has_three_feature_cards() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_sample_floor(&test_database).await;
    assert_eq!(floor["feature_progresses"].as_array().unwrap().len(), 3);
    test_database.drop_schema().await;
}

/// The review station of the development line on the sample floor.
async fn get_sample_review_station(test_database: &TestDatabase) -> Value {
    let floor: Value = get_sample_floor(test_database).await;
    let review_station: Value =
        floor["line_floors"][DEVELOPMENT_LINE_INDEX]["station_floors"][1].clone();
    assert_eq!(review_station["step_label"], "dev::review");
    review_station
}

#[tokio::test]
async fn the_review_of_the_sample_floor_has_seven_work_items() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let review_station: Value = get_sample_review_station(&test_database).await;
    assert_eq!(
        review_station["floor_work_items"].as_array().unwrap().len(),
        7
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_review_of_the_sample_floor_has_three_work_items_lacking_a_requirement() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let review_station: Value = get_sample_review_station(&test_database).await;
    assert_eq!(review_station["work_item_count_lacking_requirement"], 3);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_ages_on_the_sample_floor_are_relative_to_now() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_sample_floor(&test_database).await;
    let oldest_doing_work_item: &Value =
        &floor["line_floors"][DEVELOPMENT_LINE_INDEX]["station_floors"][0]["floor_work_items"][0];
    let days_in_step: f64 = oldest_doing_work_item["days_in_step"].as_f64().unwrap();
    // The samples put it about 11 working days in, whenever they are made.
    assert!(days_in_step > 10.0 && days_in_step < 12.0, "{days_in_step}");
    test_database.drop_schema().await;
}

/// The storage of the development line on the sample floor.
async fn get_sample_storage_floor(test_database: &TestDatabase) -> Value {
    let floor: Value = get_sample_floor(test_database).await;
    floor["line_floors"][DEVELOPMENT_LINE_INDEX]["storage_floor"].clone()
}

#[tokio::test]
async fn the_storage_of_the_sample_floor_holds_forty_work_items() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let storage_floor: Value = get_sample_storage_floor(&test_database).await;
    assert_eq!(storage_floor["work_item_count"], 40);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_storage_of_the_sample_floor_tells_the_capacity_the_configuration_gives_it() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let storage_floor: Value = get_sample_storage_floor(&test_database).await;
    assert_eq!(storage_floor["capacity"], 150);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_storage_of_the_sample_floor_shows_the_highest_priority_first() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let storage_floor: Value = get_sample_storage_floor(&test_database).await;
    let highest_priority: u32 = 1;
    assert_eq!(
        storage_floor["stored_work_items"][0]["priority"],
        highest_priority
    );
    test_database.drop_schema().await;
}

/// The iteration that started a week before this day, and the four weeks before it.
struct IterationsAround {
    current_iteration: Iteration,
    previous_iteration: Iteration,
}

fn iterations_around(today: NaiveDate) -> IterationsAround {
    let days: fn(i64) -> chrono::Duration = chrono::Duration::days;
    IterationsAround {
        current_iteration: Iteration {
            title: String::new(),
            start_date: Some(today - days(7)),
            due_date: Some(today + days(20)),
        },
        previous_iteration: Iteration {
            title: String::new(),
            start_date: Some(today - days(35)),
            due_date: Some(today - days(8)),
        },
    }
}

/// A work item closed at the end of the development line.
fn reading_of_released(
    id: i64,
    closed_at: DateTime<Utc>,
    iteration: &Iteration,
) -> ReadingOfWorkItem {
    let mut reading_of_work_item: ReadingOfWorkItem = reading_of(id);
    reading_of_work_item.work_item.state = "closed".to_string();
    reading_of_work_item.work_item.closed_at = Some(closed_at);
    reading_of_work_item.work_item.labels =
        vec![Label::from("cat::development"), Label::from("dev::release")];
    reading_of_work_item.work_item.iteration = Some(iteration.clone());
    reading_of_work_item.label_changes[0].label = Label::from("dev::release");
    reading_of_work_item
}

/// Saves two work items released in the current iteration and one in the previous. The floor is computed at the current
/// time, so the iterations are placed around today.
async fn save_released_work_items(test_database: &TestDatabase) -> IterationsAround {
    let now: DateTime<Utc> = Utc::now();
    let iterations: IterationsAround = iterations_around(now.date_naive());
    let ten_days_ago: DateTime<Utc> = now - chrono::Duration::days(10);
    save_all(
        test_database,
        &[
            reading_of_released(1, now, &iterations.current_iteration),
            reading_of_released(2, now, &iterations.current_iteration),
            reading_of_released(3, ten_days_ago, &iterations.previous_iteration),
        ],
    )
    .await;
    iterations
}

#[tokio::test]
async fn the_loading_rocket_carries_the_work_items_released_in_the_current_iteration() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let current_iteration: Iteration = save_released_work_items(&test_database)
        .await
        .current_iteration;
    let floor: Value = get_floor(&test_database).await;
    let silo: &Value = &floor["line_floors"][DEVELOPMENT_LINE_INDEX]["silo"];
    assert_eq!(
        silo["loading_rocket"],
        serde_json::json!({
            "title": "",
            "start_date": current_iteration.start_date,
            "due_date": current_iteration.due_date,
            "work_item_count": 2,
        })
    );
    assert_eq!(
        silo["loading_rocket_work_items"].as_array().unwrap().len(),
        2
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_rocket_of_the_previous_iteration_is_launched() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let previous_iteration: Iteration = save_released_work_items(&test_database)
        .await
        .previous_iteration;
    let floor: Value = get_floor(&test_database).await;
    let launched_rockets: &Value =
        &floor["line_floors"][DEVELOPMENT_LINE_INDEX]["silo"]["launched_rockets"];
    assert_eq!(launched_rockets.as_array().unwrap().len(), 1);
    assert_eq!(launched_rockets[0]["work_item_count"], 1);
    assert_eq!(
        launched_rockets[0]["due_date"],
        serde_json::json!(previous_iteration.due_date)
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn each_line_counts_the_work_items_closed_on_it() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    save_released_work_items(&test_database).await;
    let floor: Value = get_floor(&test_database).await;
    // A feeding line has its own silo; nothing was closed on it.
    assert_eq!(
        floor["line_floors"][FUNCTIONAL_LINE_INDEX]["silo"]["closed_work_item_count"],
        0
    );
    assert_eq!(
        floor["line_floors"][DEVELOPMENT_LINE_INDEX]["silo"]["closed_work_item_count"],
        3
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_line_that_ends_counts_as_released_the_work_items_closed_on_it() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    save_released_work_items(&test_database).await;
    let floor: Value = get_floor(&test_database).await;
    assert_eq!(
        floor["line_floors"][DEVELOPMENT_LINE_INDEX]["released_work_item_count"],
        3
    );
    test_database.drop_schema().await;
}

/// An epic as an issue names it: without a state, with a path for address.
fn epic_named_by_issue(epic_id: &str) -> Feature {
    Feature {
        id: epic_id.to_string(),
        title: format!("Epic {epic_id}"),
        web_url: Some(format!("/groups/example-group/-/epics/{epic_id}")),
        state: None,
    }
}

/// An epic as the list of open epics tells it.
fn open_epic(epic_id: &str) -> Feature {
    Feature {
        web_url: Some(format!(
            "https://gitlab.example/groups/example-group/-/epics/{epic_id}"
        )),
        state: Some(FeatureState::Opened),
        ..epic_named_by_issue(epic_id)
    }
}

const EPIC_NAMED_BY_FIRST: &str = "41";
const EPIC_NAMED_BY_SECOND: &str = "52";
/// An epic that is open and that no work item names.
const EPIC_NAMED_BY_NONE: &str = "77";

/// Work item 1 names the epic `EPIC_NAMED_BY_FIRST`, work item 2 the epic `EPIC_NAMED_BY_SECOND`.
fn readings_naming_epics() -> [ReadingOfWorkItem; 2] {
    [(1, EPIC_NAMED_BY_FIRST), (2, EPIC_NAMED_BY_SECOND)].map(
        |(work_item_id, epic_id): (i64, &str)| ReadingOfWorkItem {
            features: vec![epic_named_by_issue(epic_id)],
            ..reading_of(work_item_id)
        },
    )
}

/// Saves the work items, then what the source says: `EPIC_NAMED_BY_FIRST` is open, and so is `EPIC_NAMED_BY_NONE`.
async fn save_work_items_then_open_epics(test_database: &TestDatabase) {
    save_all(test_database, &readings_naming_epics()).await;
    factory_postgres::feature::save_open(
        &test_database.pool,
        &[
            open_epic(EPIC_NAMED_BY_FIRST),
            open_epic(EPIC_NAMED_BY_NONE),
        ],
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn a_feature_whose_source_told_no_state_has_a_card() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    save_all(&test_database, &readings_naming_epics()).await;
    let floor: Value = get_floor(&test_database).await;
    assert_eq!(floor["feature_progresses"].as_array().unwrap().len(), 2);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn only_the_features_open_at_their_source_have_a_card() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    save_work_items_then_open_epics(&test_database).await;
    let floor: Value = get_floor(&test_database).await;
    let feature_titles: Vec<&str> = floor["feature_progresses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|feature_progress: &Value| feature_progress["title"].as_str().unwrap())
        .collect();
    assert_eq!(feature_titles, ["Epic 41", "Epic 77"]);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_card_of_an_open_feature_links_to_the_address_the_list_of_open_epics_told() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    save_work_items_then_open_epics(&test_database).await;
    let floor: Value = get_floor(&test_database).await;
    assert_eq!(
        floor["feature_progresses"][0]["web_url"],
        "https://gitlab.example/groups/example-group/-/epics/41"
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn an_open_feature_no_work_item_names_has_a_card_with_nothing_open() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    save_work_items_then_open_epics(&test_database).await;
    let floor: Value = get_floor(&test_database).await;
    assert_eq!(floor["feature_progresses"][1]["open_work_item_count"], 0);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn saving_a_work_item_again_keeps_its_open_feature_with_its_full_address() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    save_work_items_then_open_epics(&test_database).await;
    save_all(&test_database, &readings_naming_epics()[..1]).await;
    let floor: Value = get_floor(&test_database).await;
    assert_eq!(floor["feature_progresses"].as_array().unwrap().len(), 2);
    assert_eq!(
        floor["feature_progresses"][0]["web_url"],
        "https://gitlab.example/groups/example-group/-/epics/41"
    );
    test_database.drop_schema().await;
}

/// An open work item carrying exactly these labels, whose adding was never read.
fn reading_with_labels(id: i64, labels: &[&str]) -> ReadingOfWorkItem {
    let mut reading_of_work_item: ReadingOfWorkItem = reading_of(id);
    reading_of_work_item.work_item.labels = labels.iter().copied().map(Label::from).collect();
    reading_of_work_item.label_changes.clear();
    reading_of_work_item
}

const DOING_WITHOUT_MAIN_LABEL_ID: i64 = 1;
const AT_UNKNOWN_STEP_ID: i64 = 2;
const OF_AN_UNKNOWN_LABEL_ID: i64 = 3;
const WITHOUT_LABEL_ID: i64 = 4;
const AT_DOING_ID: i64 = 5;

/// A floor that shows the ore, with one work item at a station of the development line, one spilled beside the line and three
/// of the ore.
async fn get_floor_with_ore(test_database: &TestDatabase) -> Value {
    let mut floor_configuration: FloorConfiguration = repository_configuration();
    floor_configuration.ore_factory_name = Some("Main".to_string());
    save_all(
        test_database,
        &[
            reading_with_labels(DOING_WITHOUT_MAIN_LABEL_ID, &["dev::doing"]),
            reading_with_labels(AT_UNKNOWN_STEP_ID, &["cat::development", "dev::stale"]),
            reading_with_labels(OF_AN_UNKNOWN_LABEL_ID, &["cat::support"]),
            reading_with_labels(WITHOUT_LABEL_ID, &[]),
            reading_with_labels(AT_DOING_ID, &["cat::development", "dev::doing"]),
        ],
    )
    .await;
    get_json_of(test_database, &floor_configuration, "/api/floor").await
}

fn work_item_ids(work_item_list: &Value) -> Vec<i64> {
    work_item_list
        .as_array()
        .unwrap()
        .iter()
        .map(|floor_work_item: &Value| floor_work_item["work_item_id"].as_i64().unwrap())
        .collect()
}

#[tokio::test]
async fn a_work_item_carrying_the_main_label_of_its_line_is_at_its_station() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_floor_with_ore(&test_database).await;
    let doing_station: &Value = &floor["line_floors"][DEVELOPMENT_LINE_INDEX]["station_floors"][0];
    assert_eq!(
        work_item_ids(&doing_station["floor_work_items"]),
        [AT_DOING_ID]
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_floor_shows_the_spilled_work_items_beside_their_line() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_floor_with_ore(&test_database).await;
    let spilled_work_item_ids: Vec<i64> =
        work_item_ids(&floor["line_floors"][DEVELOPMENT_LINE_INDEX]["spilled_work_items"]);
    assert_eq!(spilled_work_item_ids, [AT_UNKNOWN_STEP_ID]);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_floor_shows_the_ore_when_the_configuration_asks_for_it() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_floor_with_ore(&test_database).await;
    // Every work item is in the project `example-group/connectors`, read through the group `example-group`.
    assert_eq!(floor["ore_patches"].as_array().unwrap().len(), 1);
    assert_eq!(floor["ore_patches"][0]["name"], "connectors");
    assert_eq!(floor["ore_patches"][0]["work_item_count"], 3);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_work_item_of_the_ore_is_served_with_the_reason_why_no_line_holds_it() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_floor_with_ore(&test_database).await;
    let ore_work_item: &Value = &floor["ore_patches"][0]["ore_work_items"][0];
    assert_eq!(ore_work_item["no_line_reason"]["kind"], "no_main_label");
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_spilled_work_items_count_as_off_the_floor_like_the_ore() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_floor_with_ore(&test_database).await;
    let spilled_and_ore_count: u32 = 4;
    assert_eq!(floor["off_floor_work_item_count"], spilled_and_ore_count);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_work_items_off_the_floor_still_count_as_open() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_floor_with_ore(&test_database).await;
    let saved_work_item_count: u32 = 5;
    assert_eq!(floor["open_work_item_count"], saved_work_item_count);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn every_save_of_a_work_item_keeps_whether_an_email_created_it() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let emailed_work_item_id: i64 = 1;
    let not_emailed_work_item_id: i64 = 2;
    let mut emailed_work_item: ReadingOfWorkItem = reading_of(emailed_work_item_id);
    emailed_work_item.work_item.created_by_email = true;
    let readings_of_work_items: [ReadingOfWorkItem; 2] =
        [emailed_work_item, reading_of(not_emailed_work_item_id)];
    save_all(&test_database, &readings_of_work_items).await;
    save_all(&test_database, &readings_of_work_items).await;
    let work_item_ids_and_created_by_email: Vec<(i64, bool)> = stored_floor(&test_database.pool)
        .await
        .work_items
        .into_iter()
        .map(|work_item: WorkItem| (work_item.id, work_item.created_by_email))
        .collect();
    assert_eq!(
        work_item_ids_and_created_by_email,
        vec![
            (emailed_work_item_id, true),
            (not_emailed_work_item_id, false)
        ]
    );
    test_database.drop_schema().await;
}

const STORED_WORK_ITEM_ID: i64 = 9;
const STORED_PRIORITY: u32 = 2;

/// The floor with one work item, of priority `STORED_PRIORITY`, in the storage of the development line.
async fn get_floor_with_a_stored_work_item(test_database: &TestDatabase) -> Value {
    let mut reading_of_work_item: ReadingOfWorkItem = reading_of(STORED_WORK_ITEM_ID);
    reading_of_work_item.work_item.labels = vec![
        Label::from("cat::development"),
        Label::from("dev::backlog"),
        Label::from(format!("priority::{STORED_PRIORITY}")),
    ];
    reading_of_work_item.label_changes[0].label = Label::from("dev::backlog");
    save_all(test_database, &[reading_of_work_item]).await;
    get_floor(test_database).await
}

#[tokio::test]
async fn a_work_item_carrying_only_the_storage_label_is_stored_on_the_floor() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_floor_with_a_stored_work_item(&test_database).await;
    let storage_floor: &Value = &floor["line_floors"][DEVELOPMENT_LINE_INDEX]["storage_floor"];
    assert_eq!(storage_floor["work_item_count"], 1);
    assert_eq!(
        storage_floor["stored_work_items"][0]["work_item_id"],
        STORED_WORK_ITEM_ID
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_stored_work_item_shows_the_priority_of_its_label() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_floor_with_a_stored_work_item(&test_database).await;
    let storage_floor: &Value = &floor["line_floors"][DEVELOPMENT_LINE_INDEX]["storage_floor"];
    assert_eq!(
        storage_floor["stored_work_items"][0]["priority"],
        STORED_PRIORITY
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_stored_work_item_is_on_the_floor_but_not_started() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let floor: Value = get_floor_with_a_stored_work_item(&test_database).await;
    assert_eq!(
        floor["line_floors"][DEVELOPMENT_LINE_INDEX]["station_floors"][0]["station_state"],
        "idle"
    );
    assert_eq!(floor["off_floor_work_item_count"], 0);
    assert_eq!(
        floor["feature_progresses"][0]["not_started_work_item_count"],
        1
    );
    test_database.drop_schema().await;
}
