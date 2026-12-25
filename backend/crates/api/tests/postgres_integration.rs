//! Runs the store queries, the sample seeding, the sync with the Postgres implementation, `/api/floor` and `GET /api/sync` against a real Postgres.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set, for example
//! `postgres://postgres:test@localhost:5544/postgres`. Every test works in its own schema, dropped at the end.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use factory_api::{AppState, router, seed_sample_work_items};
use factory_domain::feature::{FeatureAtSource, FeatureState};
use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::iteration::Iteration;
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::merge_request::MergeRequest;
use factory_domain::sync_run::{SyncCounts, SyncRun, SyncState};
use factory_domain::synced_work_item::SyncedWorkItem;
use factory_domain::work_item::WorkItem;
use factory_gitlab::{GitlabError, Issue};
use factory_store::sync_run::SyncRunStart;
use factory_store::{PgPool, sync_run, synced_floor, synced_work_item, work_item};
use factory_sync::{IssueSource, sync_now};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::Executor;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

static NEXT_SCHEMA: AtomicU32 = AtomicU32::new(0);

/// A pool on a fresh schema with the migrations applied.
struct TestDatabase {
    pool: PgPool,
    admin: PgPool,
    schema: String,
}

impl TestDatabase {
    /// `None` when `TEST_DATABASE_URL` is unset.
    async fn create() -> Option<Self> {
        let database_url = std::env::var("TEST_DATABASE_URL")
            .ok()
            .filter(|database_url| !database_url.is_empty())?;
        let schema = format!(
            "test_{}_{}",
            std::process::id(),
            NEXT_SCHEMA.fetch_add(1, Ordering::SeqCst)
        );
        let admin = PgPoolOptions::new()
            .max_connections(1)
            .connect(&database_url)
            .await
            .unwrap();
        admin
            .execute(format!("CREATE SCHEMA {schema}").as_str())
            .await
            .unwrap();
        let search_path = format!("SET search_path TO {schema}");
        let pool = PgPoolOptions::new()
            .max_connections(4)
            .after_connect(move |connection, _| {
                let search_path = search_path.clone();
                Box::pin(async move {
                    connection.execute(search_path.as_str()).await?;
                    Ok(())
                })
            })
            .connect(&database_url)
            .await
            .unwrap();
        factory_store::run_migrations(&pool).await.unwrap();
        Some(Self {
            pool,
            admin,
            schema,
        })
    }

    async fn drop_schema(self) {
        self.pool.close().await;
        let _ = self
            .admin
            .execute(format!("DROP SCHEMA {} CASCADE", self.schema).as_str())
            .await;
    }
}

fn repository_floor_configuration() -> FloorConfiguration {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
    factory_config::load_floor_configuration(&path).unwrap()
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
        labels: vec!["dev::doing".to_string()],
        created_by_email: false,
    }
}

fn synced_work_item_of(id: i64) -> SyncedWorkItem {
    SyncedWorkItem {
        work_item: work_item_of(id),
        features: vec![FeatureAtSource {
            source_ref: "41".to_string(),
            title: "Billing".to_string(),
            web_url: Some("https://gitlab.example/epics/41".to_string()),
            state: None,
        }],
        label_changes: vec![LabelChange {
            work_item_id: id,
            label: "dev::doing".to_string(),
            action: LabelAction::Added,
            changed_at: december(3),
        }],
        merge_requests: vec![MergeRequest {
            id: id + 1000,
            iid: id + 5,
            repository: "example-group/api".to_string(),
            work_item_id: Some(id),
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

async fn save_all(test_database: &TestDatabase, synced_work_items: &[SyncedWorkItem]) {
    for synced_work_item in synced_work_items {
        synced_work_item::save(&test_database.pool, synced_work_item)
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn a_saved_work_item_comes_back_unchanged() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let synced_work_item = synced_work_item_of(7);
    // Saving again is an update, not a duplicate.
    for _ in 0..2 {
        save_all(&test_database, std::slice::from_ref(&synced_work_item)).await;
    }

    let synced_floor = synced_floor::load(&test_database.pool).await.unwrap();
    assert_eq!(synced_floor.work_items, vec![synced_work_item.work_item]);
    assert_eq!(synced_floor.label_changes, synced_work_item.label_changes);
    assert_eq!(synced_floor.merge_requests, synced_work_item.merge_requests);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_saved_work_item_comes_back_in_its_feature() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    save_all(&test_database, &[synced_work_item_of(7)]).await;

    let synced_floor = synced_floor::load(&test_database.pool).await.unwrap();
    assert_eq!(synced_floor.features[0].title, "Billing");
    assert_eq!(synced_floor.feature_memberships[0].work_item_id, 7);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn saving_a_work_item_again_adds_no_duplicate() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    save_all(
        &test_database,
        &[synced_work_item_of(7), synced_work_item_of(7)],
    )
    .await;

    assert_eq!(work_item::count(&test_database.pool).await.unwrap(), 1);
    let synced_floor = synced_floor::load(&test_database.pool).await.unwrap();
    assert_eq!(synced_floor.features.len(), 1);
    assert_eq!(synced_floor.feature_memberships.len(), 1);
    test_database.drop_schema().await;
}

/// Work item 7 after it was renamed, left its feature and lost its label.
fn changed_synced_work_item() -> SyncedWorkItem {
    let mut synced_work_item = synced_work_item_of(7);
    synced_work_item.work_item.title = "TASK-7 Renamed".to_string();
    synced_work_item.features.clear();
    synced_work_item.label_changes.push(LabelChange {
        work_item_id: 7,
        label: "dev::doing".to_string(),
        action: LabelAction::Removed,
        changed_at: december(5),
    });
    synced_work_item
}

#[tokio::test]
async fn saving_a_changed_work_item_replaces_its_title_with_its_features() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    save_all(
        &test_database,
        &[synced_work_item_of(7), changed_synced_work_item()],
    )
    .await;

    let synced_floor = synced_floor::load(&test_database.pool).await.unwrap();
    assert_eq!(synced_floor.work_items[0].title, "TASK-7 Renamed");
    assert!(synced_floor.feature_memberships.is_empty());
    test_database.drop_schema().await;
}

#[tokio::test]
async fn saving_a_changed_work_item_keeps_its_history() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    save_all(
        &test_database,
        &[synced_work_item_of(7), changed_synced_work_item()],
    )
    .await;

    let synced_floor = synced_floor::load(&test_database.pool).await.unwrap();
    assert_eq!(synced_floor.label_changes.len(), 2);
    assert_eq!(synced_floor.label_changes[1].action, LabelAction::Removed);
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
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let pool = &test_database.pool;
    assert_eq!(sync_run::latest(pool).await.unwrap(), None);
    assert_eq!(sync_run::last_succeeded(pool).await.unwrap(), None);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn only_one_sync_run_runs_at_a_time() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let pool = &test_database.pool;
    let running_sync_run = started_sync_run(pool).await;
    assert_eq!(running_sync_run.state, SyncState::Running);
    let SyncRunStart::AlreadyRunning(reported_sync_run) = sync_run::start(pool).await.unwrap()
    else {
        panic!("the second run must not start");
    };
    assert_eq!(reported_sync_run.id, running_sync_run.id);
    assert_eq!(
        sync_run::last_succeeded_started_at(pool).await.unwrap(),
        None
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_sync_run_that_succeeds_is_finished_with_its_counts() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let pool = &test_database.pool;
    let started_sync_run = started_sync_run(pool).await;
    let sync_counts = SyncCounts {
        work_items: 2,
        label_changes: 5,
        merge_requests: 1,
    };
    let succeeded_sync_run = sync_run::finish_succeeded(pool, started_sync_run.id, sync_counts)
        .await
        .unwrap();
    assert_eq!(succeeded_sync_run.state, SyncState::Succeeded);
    assert_eq!(succeeded_sync_run.counts, Some(sync_counts));
    assert!(succeeded_sync_run.finished_at.is_some());
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_last_success_dates_from_the_start_of_its_run() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let pool = &test_database.pool;
    let started_sync_run = started_sync_run(pool).await;
    sync_run::finish_succeeded(pool, started_sync_run.id, SyncCounts::default())
        .await
        .unwrap();
    assert_eq!(
        sync_run::last_succeeded_started_at(pool).await.unwrap(),
        Some(started_sync_run.started_at)
    );
    test_database.drop_schema().await;
}

/// Starts a first run that succeeds, then a second that fails with the message `boom`.
async fn succeeded_then_failed_sync_runs(pool: &PgPool) -> [SyncRun; 2] {
    let first_sync_run = started_sync_run(pool).await;
    let succeeded_sync_run =
        sync_run::finish_succeeded(pool, first_sync_run.id, SyncCounts::default())
            .await
            .unwrap();
    let second_sync_run = started_sync_run(pool).await;
    let failed_sync_run = sync_run::finish_failed(pool, second_sync_run.id, "boom")
        .await
        .unwrap();
    [succeeded_sync_run, failed_sync_run]
}

#[tokio::test]
async fn a_sync_run_that_fails_is_the_latest_with_its_message() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let pool = &test_database.pool;
    let [_, failed_sync_run] = succeeded_then_failed_sync_runs(pool).await;
    assert_eq!(failed_sync_run.state, SyncState::Failed);
    assert_eq!(failed_sync_run.error_message.as_deref(), Some("boom"));
    assert_eq!(
        sync_run::latest(pool).await.unwrap().unwrap().id,
        failed_sync_run.id
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_failed_sync_run_does_not_replace_the_last_that_succeeded() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let pool = &test_database.pool;
    let [succeeded_sync_run, _] = succeeded_then_failed_sync_runs(pool).await;
    assert_eq!(
        sync_run::last_succeeded(pool).await.unwrap().unwrap().id,
        succeeded_sync_run.id
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_sync_run_left_running_by_a_stopped_process_becomes_failed() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let pool = &test_database.pool;
    let started_sync_run = started_sync_run(pool).await;
    sync_run::fail_interrupted(pool).await.unwrap();
    let interrupted_sync_run = sync_run::latest(pool).await.unwrap().unwrap();
    assert_eq!(interrupted_sync_run.id, started_sync_run.id);
    assert_eq!(interrupted_sync_run.state, SyncState::Failed);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_sync_status_of_a_database_never_synced_is_empty() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let sync_status = get_json(&test_database, "/api/sync").await;
    assert_eq!(sync_status["latest"], Value::Null);
    assert_eq!(sync_status["last_succeeded"], Value::Null);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_sync_status_tells_the_latest_run_even_when_it_failed() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let [_, failed_sync_run] = succeeded_then_failed_sync_runs(&test_database.pool).await;
    let sync_status = get_json(&test_database, "/api/sync").await;
    assert_eq!(sync_status["latest"]["id"], failed_sync_run.id);
    assert_eq!(sync_status["latest"]["state"], "failed");
    assert_eq!(sync_status["latest"]["error_message"], "boom");
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_sync_status_tells_the_last_run_that_succeeded() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let [succeeded_sync_run, _] = succeeded_then_failed_sync_runs(&test_database.pool).await;
    let sync_status = get_json(&test_database, "/api/sync").await;
    assert_eq!(sync_status["last_succeeded"]["id"], succeeded_sync_run.id);
    assert_eq!(sync_status["last_succeeded"]["state"], "succeeded");
    test_database.drop_schema().await;
}

/// A source with two fixed issues, to run the real `sync_now` against the Postgres store.
struct TwoIssues;

impl IssueSource for TwoIssues {
    async fn changed_issues(
        &self,
        _since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Issue>, GitlabError> {
        Ok([1, 2]
            .map(|id| Issue {
                work_item: work_item_of(id),
                features: vec![],
            })
            .to_vec())
    }

    async fn label_changes(&self, work_item: &WorkItem) -> Result<Vec<LabelChange>, GitlabError> {
        Ok(synced_work_item_of(work_item.id).label_changes)
    }

    async fn merge_requests(&self, work_item: &WorkItem) -> Result<Vec<MergeRequest>, GitlabError> {
        Ok(synced_work_item_of(work_item.id).merge_requests)
    }
}

#[tokio::test]
async fn a_sync_saves_in_postgres_as_many_work_items_as_it_counts() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let sync_run = sync_now(&TwoIssues, &test_database.pool).await.unwrap();
    assert_eq!(sync_run.state, SyncState::Succeeded);
    assert_eq!(
        sync_run.counts,
        Some(SyncCounts {
            work_items: 2,
            label_changes: 2,
            merge_requests: 2
        })
    );
    assert_eq!(work_item::count(&test_database.pool).await.unwrap(), 2);
    test_database.drop_schema().await;
}

async fn get_floor(test_database: &TestDatabase) -> Value {
    get_json(test_database, "/api/floor").await
}

async fn get_json(test_database: &TestDatabase, route_path: &str) -> Value {
    get_json_of(test_database, repository_floor_configuration(), route_path).await
}

async fn get_json_of(
    test_database: &TestDatabase,
    floor_configuration: FloorConfiguration,
    route_path: &str,
) -> Value {
    let app = router(AppState {
        floor_configuration: Arc::new(floor_configuration),
        database: test_database.pool.clone(),
        gitlab_issue_source: None,
    });
    let response = app
        .oneshot(Request::get(route_path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&body).unwrap()
}

#[tokio::test]
async fn an_empty_database_gives_an_empty_floor() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let floor = get_floor(&test_database).await;
    assert_eq!(floor["released_work_item_count"], 0);
    assert_eq!(floor["line_floors"].as_array().unwrap().len(), 4);
    test_database.drop_schema().await;
}

/// Fills the database with the sample work items as of now, and returns how many were saved.
async fn seed(test_database: &TestDatabase) -> usize {
    seed_sample_work_items(
        &test_database.pool,
        &repository_floor_configuration(),
        Utc::now(),
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn the_sample_work_items_fill_an_empty_database_only() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    assert!(seed(&test_database).await > 20);
    // A database that holds work items is left alone.
    assert_eq!(seed(&test_database).await, 0);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_sample_floor_has_the_counts_of_the_mockup() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    seed(&test_database).await;
    let floor = get_floor(&test_database).await;
    assert_eq!(floor["released_work_item_count"], 6);
    assert_eq!(floor["line_floors"][3]["released_work_item_count"], 6);
    assert_eq!(floor["line_floors"][0]["released_work_item_count"], 0);
    assert_eq!(floor["off_floor_work_item_count"], 0);
    assert_eq!(
        floor["line_floors"][0]["exit_counts"][0]["work_item_count"],
        2
    );
    assert_eq!(floor["feature_progresses"].as_array().unwrap().len(), 3);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_review_of_the_sample_floor_has_three_items_lacking_a_requirement() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    seed(&test_database).await;
    let floor = get_floor(&test_database).await;
    let review_station = &floor["line_floors"][3]["station_floors"][1];
    assert_eq!(review_station["step_label"], "dev::review");
    assert_eq!(review_station["floor_items"].as_array().unwrap().len(), 7);
    assert_eq!(review_station["work_item_count_lacking_requirement"], 3);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_ages_on_the_sample_floor_are_relative_to_now() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    seed(&test_database).await;
    let floor = get_floor(&test_database).await;
    // The oldest item of "doing" is about 11 working days in.
    let days_in_step =
        floor["line_floors"][3]["station_floors"][0]["floor_items"][0]["days_in_step"]
            .as_f64()
            .unwrap();
    assert!(days_in_step > 10.0 && days_in_step < 12.0, "{days_in_step}");
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_storage_of_the_sample_floor_shows_the_highest_priority_first() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    seed(&test_database).await;
    let floor = get_floor(&test_database).await;
    let storage_floor = &floor["line_floors"][3]["storage_floor"];
    assert_eq!(storage_floor["work_item_count"], 40);
    assert_eq!(storage_floor["capacity"], 150);
    assert_eq!(storage_floor["stored_items"][0]["priority"], 1);
    test_database.drop_schema().await;
}

/// The iteration that started a week before this day, and the four weeks before it.
struct IterationsAround {
    current_iteration: Iteration,
    previous_iteration: Iteration,
}

fn iterations_around(today: NaiveDate) -> IterationsAround {
    let days = chrono::Duration::days;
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
fn released_work_item_of(
    id: i64,
    closed_at: DateTime<Utc>,
    iteration: &Iteration,
) -> SyncedWorkItem {
    let mut synced_work_item = synced_work_item_of(id);
    synced_work_item.work_item.state = "closed".to_string();
    synced_work_item.work_item.closed_at = Some(closed_at);
    synced_work_item.work_item.labels = vec!["dev::release".to_string()];
    synced_work_item.work_item.iteration = Some(iteration.clone());
    synced_work_item.label_changes[0].label = "dev::release".to_string();
    synced_work_item
}

/// Saves two work items released in the current iteration and one in the previous. The floor is computed at the current
/// time, so the iterations are placed around today.
async fn save_released_work_items(test_database: &TestDatabase) -> IterationsAround {
    let now = Utc::now();
    let iterations = iterations_around(now.date_naive());
    let ten_days_ago = now - chrono::Duration::days(10);
    save_all(
        test_database,
        &[
            released_work_item_of(1, now, &iterations.current_iteration),
            released_work_item_of(2, now, &iterations.current_iteration),
            released_work_item_of(3, ten_days_ago, &iterations.previous_iteration),
        ],
    )
    .await;
    iterations
}

#[tokio::test]
async fn the_loading_rocket_carries_the_items_released_in_the_current_iteration() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let current_iteration = save_released_work_items(&test_database)
        .await
        .current_iteration;
    let floor = get_floor(&test_database).await;
    let silo = &floor["line_floors"][3]["silo"];
    assert_eq!(
        silo["loading_rocket"],
        serde_json::json!({
            "title": "",
            "start_date": current_iteration.start_date,
            "due_date": current_iteration.due_date,
            "work_item_count": 2,
        })
    );
    assert_eq!(silo["loading_rocket_items"].as_array().unwrap().len(), 2);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_rocket_of_the_previous_iteration_is_launched() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let previous_iteration = save_released_work_items(&test_database)
        .await
        .previous_iteration;
    let floor = get_floor(&test_database).await;
    let launched_rockets = &floor["line_floors"][3]["silo"]["launched_rockets"];
    assert_eq!(launched_rockets.as_array().unwrap().len(), 1);
    assert_eq!(launched_rockets[0]["work_item_count"], 1);
    assert_eq!(
        launched_rockets[0]["due_date"],
        serde_json::json!(previous_iteration.due_date)
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn each_line_counts_the_items_closed_on_it() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    save_released_work_items(&test_database).await;
    let floor = get_floor(&test_database).await;
    // A feeding line has its own silo; nothing was closed on it.
    assert_eq!(floor["line_floors"][0]["silo"]["closed_work_item_count"], 0);
    assert_eq!(floor["line_floors"][3]["silo"]["closed_work_item_count"], 3);
    assert_eq!(floor["line_floors"][3]["released_work_item_count"], 3);
    test_database.drop_schema().await;
}

/// An epic as an issue names it: without a state, with a path for address.
fn epic_named_by_issue(source_ref: &str) -> FeatureAtSource {
    FeatureAtSource {
        source_ref: source_ref.to_string(),
        title: format!("Epic {source_ref}"),
        web_url: Some(format!("/groups/example-group/-/epics/{source_ref}")),
        state: None,
    }
}

/// An epic as the list of open epics tells it.
fn open_epic(source_ref: &str) -> FeatureAtSource {
    FeatureAtSource {
        web_url: Some(format!(
            "https://gitlab.example/groups/example-group/-/epics/{source_ref}"
        )),
        state: Some(FeatureState::Opened),
        ..epic_named_by_issue(source_ref)
    }
}

/// Work item 1 names the epic 41, work item 2 the epic 52.
fn work_items_naming_epics() -> [SyncedWorkItem; 2] {
    [(1, "41"), (2, "52")].map(|(work_item_id, source_ref)| SyncedWorkItem {
        features: vec![epic_named_by_issue(source_ref)],
        ..synced_work_item_of(work_item_id)
    })
}

/// Saves the work items, then what the source says: the epic 41 is open, and so is 77, which no work item names yet.
async fn save_work_items_then_open_epics(test_database: &TestDatabase) {
    save_all(test_database, &work_items_naming_epics()).await;
    factory_store::feature::save_open(&test_database.pool, &[open_epic("41"), open_epic("77")])
        .await
        .unwrap();
}

#[tokio::test]
async fn a_feature_whose_source_told_no_state_has_a_card() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    save_all(&test_database, &work_items_naming_epics()).await;
    let floor = get_floor(&test_database).await;
    assert_eq!(floor["feature_progresses"].as_array().unwrap().len(), 2);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn only_the_features_open_at_their_source_have_a_card() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    save_work_items_then_open_epics(&test_database).await;
    let floor = get_floor(&test_database).await;
    let feature_titles: Vec<&str> = floor["feature_progresses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|feature_progress| feature_progress["title"].as_str().unwrap())
        .collect();
    assert_eq!(feature_titles, ["Epic 41", "Epic 77"]);
    assert_eq!(
        floor["feature_progresses"][0]["web_url"],
        "https://gitlab.example/groups/example-group/-/epics/41"
    );
    assert_eq!(floor["feature_progresses"][1]["open_work_item_count"], 0);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn saving_a_work_item_again_keeps_its_open_feature_with_its_full_address() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    save_work_items_then_open_epics(&test_database).await;
    save_all(&test_database, &work_items_naming_epics()[..1]).await;
    let floor = get_floor(&test_database).await;
    assert_eq!(floor["feature_progresses"].as_array().unwrap().len(), 2);
    assert_eq!(
        floor["feature_progresses"][0]["web_url"],
        "https://gitlab.example/groups/example-group/-/epics/41"
    );
    test_database.drop_schema().await;
}

/// An open work item carrying exactly these labels, whose adding was never read.
fn work_item_with_labels(id: i64, labels: &[&str]) -> SyncedWorkItem {
    let mut synced_work_item = synced_work_item_of(id);
    synced_work_item.work_item.labels = labels.iter().map(|label| label.to_string()).collect();
    synced_work_item.label_changes.clear();
    synced_work_item
}

/// A floor that shows the ore and whose development line has a category, with one work item at a station,
/// two spilled beside the line and two of the ore.
async fn get_floor_with_ore(test_database: &TestDatabase) -> Value {
    let mut floor_configuration = repository_floor_configuration();
    floor_configuration.lines[3].category = Some("cat::dev".to_string());
    floor_configuration.ore = true;
    floor_configuration.ore_factory_name = Some("Main".to_string());
    save_all(
        test_database,
        &[
            work_item_with_labels(1, &["dev::doing"]),
            work_item_with_labels(2, &["cat::dev", "dev::stale"]),
            work_item_with_labels(3, &["cat::support"]),
            work_item_with_labels(4, &[]),
            work_item_with_labels(5, &["cat::dev", "dev::doing"]),
        ],
    )
    .await;
    get_json_of(test_database, floor_configuration, "/api/floor").await
}

fn work_item_ids(item_list: &Value) -> Vec<i64> {
    item_list
        .as_array()
        .unwrap()
        .iter()
        .map(|floor_item| floor_item["work_item_id"].as_i64().unwrap())
        .collect()
}

#[tokio::test]
async fn the_floor_shows_the_spilled_items_beside_their_line() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let floor = get_floor_with_ore(&test_database).await;
    let development_floor = &floor["line_floors"][3];
    assert_eq!(
        work_item_ids(&development_floor["station_floors"][0]["floor_items"]),
        [5]
    );
    let mut spilled_work_item_ids = work_item_ids(&development_floor["spilled_items"]);
    spilled_work_item_ids.sort();
    assert_eq!(spilled_work_item_ids, [1, 2]);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_floor_shows_the_ore_when_the_configuration_asks_for_it() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let floor = get_floor_with_ore(&test_database).await;
    // Every work item is in the project `example-group/connectors`, read through the group `example-group`.
    assert_eq!(floor["ore_patches"].as_array().unwrap().len(), 1);
    assert_eq!(floor["ore_patches"][0]["name"], "connectors");
    assert_eq!(floor["ore_patches"][0]["work_item_count"], 2);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_spilled_items_count_as_off_the_floor_like_the_ore() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let floor = get_floor_with_ore(&test_database).await;
    assert_eq!(floor["off_floor_work_item_count"], 4);
    assert_eq!(floor["open_work_item_count"], 5);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn every_save_of_a_work_item_keeps_whether_an_email_created_it() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let mut created_by_email = synced_work_item_of(1);
    created_by_email.work_item.created_by_email = true;
    let synced_work_items = [created_by_email, synced_work_item_of(2)];
    save_all(&test_database, &synced_work_items).await;
    save_all(&test_database, &synced_work_items).await;
    let ids_and_created_by_email: Vec<(i64, bool)> = work_item::all(&test_database.pool)
        .await
        .unwrap()
        .into_iter()
        .map(|work_item| (work_item.id, work_item.created_by_email))
        .collect();
    assert_eq!(ids_and_created_by_email, vec![(1, true), (2, false)]);
    test_database.drop_schema().await;
}

/// The floor with one work item, of priority 2, in the storage of the development line.
async fn get_floor_with_a_stored_item(test_database: &TestDatabase) -> Value {
    let mut synced_work_item = synced_work_item_of(9);
    synced_work_item.work_item.labels = vec!["dev::backlog".to_string(), "priority::2".to_string()];
    synced_work_item.label_changes[0].label = "dev::backlog".to_string();
    save_all(test_database, &[synced_work_item]).await;
    get_floor(test_database).await
}

#[tokio::test]
async fn a_work_item_carrying_only_the_storage_label_is_stored_on_the_floor() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let floor = get_floor_with_a_stored_item(&test_database).await;
    let storage_floor = &floor["line_floors"][3]["storage_floor"];
    assert_eq!(storage_floor["work_item_count"], 1);
    assert_eq!(storage_floor["stored_items"][0]["work_item_id"], 9);
    assert_eq!(storage_floor["stored_items"][0]["priority"], 2);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_stored_work_item_is_on_the_floor_but_not_started() {
    let Some(test_database) = TestDatabase::create().await else {
        return;
    };
    let floor = get_floor_with_a_stored_item(&test_database).await;
    assert_eq!(
        floor["line_floors"][3]["station_floors"][0]["station_state"],
        "idle"
    );
    assert_eq!(floor["off_floor_work_item_count"], 0);
    assert_eq!(
        floor["feature_progresses"][0]["not_started_work_item_count"],
        1
    );
    test_database.drop_schema().await;
}
