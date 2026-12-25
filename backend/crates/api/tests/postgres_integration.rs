//! Runs the store queries, the sample seeding, the sync with the Postgres implementation, `/api/floor` and `GET /api/sync` against a real Postgres.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set, for example
//! `postgres://postgres:test@localhost:5544/postgres`. Every test works in its own schema, dropped at the end.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{DateTime, TimeZone, Utc};
use factory_api::{AppState, router, seed_sample_data};
use factory_domain::factory::Factory;
use factory_domain::feature::FeatureAtSource;
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::merge_request::MergeRequest;
use factory_domain::sync_run::{SyncCounts, SyncState};
use factory_domain::synced_work_item::SyncedWorkItem;
use factory_domain::work_item::WorkItem;
use factory_gitlab::{GitlabError, Issue};
use factory_store::sync_run::SyncRunStart;
use factory_store::{PgPool, sync_run, synced_factory, synced_work_item, work_item};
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
        let url = std::env::var("TEST_DATABASE_URL")
            .ok()
            .filter(|value| !value.is_empty())?;
        let schema = format!(
            "test_{}_{}",
            std::process::id(),
            NEXT_SCHEMA.fetch_add(1, Ordering::SeqCst)
        );
        let admin = PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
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
            .connect(&url)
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

fn repository_factory() -> Factory {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
    factory_config::load_factory(&path).unwrap()
}

fn at(day: u32) -> DateTime<Utc> {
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
        iteration: Some(factory_domain::iteration::Iteration {
            title: "Sprint 1".to_string(),
            start_date: chrono::NaiveDate::from_ymd_opt(2026, 12, 1),
            due_date: chrono::NaiveDate::from_ymd_opt(2026, 12, 14),
        }),
        start_date: None,
        due_date: chrono::NaiveDate::from_ymd_opt(2027, 1, 1),
        created_at: at(1),
        updated_at: at(2),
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
            changed_at: at(3),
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
            created_at: at(3),
            updated_at: at(4),
            merged_at: None,
        }],
    }
}

#[tokio::test]
async fn saved_work_items_come_back_unchanged() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    let synced_work_item = synced_work_item_of(7);
    synced_work_item::save(&database.pool, &synced_work_item)
        .await
        .unwrap();
    // Saving again is an update, not a duplicate.
    synced_work_item::save(&database.pool, &synced_work_item)
        .await
        .unwrap();

    let synced_factory = synced_factory::load(&database.pool).await.unwrap();
    assert_eq!(
        synced_factory.work_items,
        vec![synced_work_item.work_item.clone()]
    );
    assert_eq!(synced_factory.label_changes, synced_work_item.label_changes);
    assert_eq!(
        synced_factory.merge_requests,
        synced_work_item.merge_requests
    );
    assert_eq!(synced_factory.features.len(), 1);
    assert_eq!(synced_factory.features[0].title, "Billing");
    assert_eq!(synced_factory.feature_memberships.len(), 1);
    assert_eq!(synced_factory.feature_memberships[0].work_item_id, 7);
    assert_eq!(work_item::count(&database.pool).await.unwrap(), 1);
    database.drop_schema().await;
}

#[tokio::test]
async fn a_changed_work_item_replaces_its_features_and_keeps_its_history() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    synced_work_item::save(&database.pool, &synced_work_item_of(7))
        .await
        .unwrap();
    let mut changed = synced_work_item_of(7);
    changed.work_item.title = "TASK-7 Renamed".to_string();
    changed.features = vec![];
    changed.label_changes.push(LabelChange {
        work_item_id: 7,
        label: "dev::doing".to_string(),
        action: LabelAction::Removed,
        changed_at: at(5),
    });
    synced_work_item::save(&database.pool, &changed)
        .await
        .unwrap();

    let synced_factory = synced_factory::load(&database.pool).await.unwrap();
    assert_eq!(synced_factory.work_items[0].title, "TASK-7 Renamed");
    assert!(synced_factory.feature_memberships.is_empty());
    assert_eq!(synced_factory.label_changes.len(), 2);
    assert_eq!(synced_factory.label_changes[1].action, LabelAction::Removed);
    database.drop_schema().await;
}

#[tokio::test]
async fn only_one_sync_run_runs_at_a_time() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    let pool = &database.pool;
    assert_eq!(sync_run::latest(pool).await.unwrap(), None);
    let SyncRunStart::Started(first) = sync_run::start(pool).await.unwrap() else {
        panic!("the first run must start");
    };
    assert_eq!(first.state, SyncState::Running);
    let SyncRunStart::AlreadyRunning(reported) = sync_run::start(pool).await.unwrap() else {
        panic!("the second run must not start");
    };
    assert_eq!(reported.id, first.id);

    assert_eq!(
        sync_run::last_succeeded_started_at(pool).await.unwrap(),
        None
    );
    let counts = SyncCounts {
        work_items: 2,
        label_changes: 5,
        merge_requests: 1,
    };
    let done = sync_run::finish_succeeded(pool, first.id, counts)
        .await
        .unwrap();
    assert_eq!(done.state, SyncState::Succeeded);
    assert_eq!(done.counts, Some(counts));
    assert!(done.finished_at.is_some());
    assert_eq!(
        sync_run::last_succeeded_started_at(pool).await.unwrap(),
        Some(first.started_at)
    );

    let SyncRunStart::Started(second) = sync_run::start(pool).await.unwrap() else {
        panic!("a new run starts once none runs");
    };
    let failed = sync_run::finish_failed(pool, second.id, "boom")
        .await
        .unwrap();
    assert_eq!(failed.state, SyncState::Failed);
    assert_eq!(failed.error_message.as_deref(), Some("boom"));
    assert_eq!(sync_run::latest(pool).await.unwrap().unwrap().id, second.id);

    let SyncRunStart::Started(third) = sync_run::start(pool).await.unwrap() else {
        panic!("a new run starts once none runs");
    };
    sync_run::fail_interrupted(pool).await.unwrap();
    let interrupted = sync_run::latest(pool).await.unwrap().unwrap();
    assert_eq!(interrupted.id, third.id);
    assert_eq!(interrupted.state, SyncState::Failed);
    database.drop_schema().await;
}

#[tokio::test]
async fn get_sync_reports_the_latest_run_and_the_last_succeeded_one() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    let pool = &database.pool;
    let empty = get_json(&database, "/api/sync").await;
    assert_eq!(empty["latest"], Value::Null);
    assert_eq!(empty["last_succeeded"], Value::Null);
    assert_eq!(sync_run::last_succeeded(pool).await.unwrap(), None);

    let SyncRunStart::Started(first) = sync_run::start(pool).await.unwrap() else {
        panic!("the first run must start");
    };
    sync_run::finish_succeeded(pool, first.id, SyncCounts::default())
        .await
        .unwrap();
    let SyncRunStart::Started(second) = sync_run::start(pool).await.unwrap() else {
        panic!("a new run starts once none runs");
    };
    sync_run::finish_failed(pool, second.id, "boom")
        .await
        .unwrap();
    assert_eq!(
        sync_run::last_succeeded(pool).await.unwrap().unwrap().id,
        first.id
    );

    let status = get_json(&database, "/api/sync").await;
    assert_eq!(status["latest"]["id"], second.id);
    assert_eq!(status["latest"]["state"], "failed");
    assert_eq!(status["latest"]["error_message"], "boom");
    assert_eq!(status["last_succeeded"]["id"], first.id);
    assert_eq!(status["last_succeeded"]["state"], "succeeded");
    database.drop_schema().await;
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
async fn a_sync_writes_into_postgres_and_records_its_counts() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    let run = sync_now(&TwoIssues, &database.pool).await.unwrap();
    assert_eq!(run.state, SyncState::Succeeded);
    assert_eq!(
        run.counts,
        Some(SyncCounts {
            work_items: 2,
            label_changes: 2,
            merge_requests: 2
        })
    );
    assert_eq!(work_item::count(&database.pool).await.unwrap(), 2);
    database.drop_schema().await;
}

async fn get_floor(database: &TestDatabase) -> Value {
    get_json(database, "/api/floor").await
}

async fn get_json(database: &TestDatabase, path: &str) -> Value {
    get_json_of(database, repository_factory(), path).await
}

async fn get_json_of(database: &TestDatabase, factory: Factory, path: &str) -> Value {
    let app = router(AppState {
        factory: Arc::new(factory),
        database: database.pool.clone(),
        gitlab: None,
    });
    let response = app
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn an_empty_database_gives_an_empty_floor() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    let floor = get_floor(&database).await;
    assert_eq!(floor["released_work_item_count"], 0);
    assert_eq!(floor["line_floors"].as_array().unwrap().len(), 4);
    database.drop_schema().await;
}

#[tokio::test]
async fn sample_data_fills_an_empty_database_once_and_shows_on_the_floor() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    let factory = repository_factory();
    let now = Utc::now();
    let saved = seed_sample_data(&database.pool, &factory, now)
        .await
        .unwrap();
    assert!(saved > 20);
    // A database that holds work items is left alone.
    assert_eq!(
        seed_sample_data(&database.pool, &factory, now)
            .await
            .unwrap(),
        0
    );

    let floor = get_floor(&database).await;
    assert_eq!(floor["released_work_item_count"], 6);
    assert_eq!(floor["line_floors"][3]["released_work_item_count"], 6);
    assert_eq!(floor["line_floors"][0]["released_work_item_count"], 0);
    assert_eq!(floor["off_floor_work_item_count"], 0);
    let review = floor["line_floors"][3]["station_floors"][1].clone();
    assert_eq!(review["step_label"], "dev::review");
    assert_eq!(review["floor_items"].as_array().unwrap().len(), 7);
    assert_eq!(review["work_item_count_lacking_requirement"], 3);
    assert_eq!(
        floor["line_floors"][0]["exit_counts"][0]["work_item_count"],
        2
    );
    assert_eq!(floor["feature_progresses"].as_array().unwrap().len(), 3);
    // Ages are relative to now: the oldest item of "doing" is about 11 working days in.
    let doing_days = floor["line_floors"][3]["station_floors"][0]["floor_items"][0]["days_in_step"]
        .as_f64()
        .unwrap();
    assert!(doing_days > 10.0 && doing_days < 12.0, "{doing_days}");
    let storage = &floor["line_floors"][3]["storage_floor"];
    assert_eq!(storage["work_item_count"], 40);
    assert_eq!(storage["capacity"], 150);
    assert_eq!(storage["stored_items"][0]["priority"], 1);
    database.drop_schema().await;
}

/// A work item closed at the end of the development line at `closed_at`, planned in the iteration of those dates.
fn released_work_item_of(
    id: i64,
    closed_at: DateTime<Utc>,
    iteration_start: chrono::NaiveDate,
    iteration_due: chrono::NaiveDate,
) -> SyncedWorkItem {
    let mut synced_work_item = synced_work_item_of(id);
    synced_work_item.work_item.state = "closed".to_string();
    synced_work_item.work_item.closed_at = Some(closed_at);
    synced_work_item.work_item.labels = vec!["dev::release".to_string()];
    synced_work_item.work_item.iteration = Some(factory_domain::iteration::Iteration {
        title: String::new(),
        start_date: Some(iteration_start),
        due_date: Some(iteration_due),
    });
    synced_work_item.label_changes[0].label = "dev::release".to_string();
    synced_work_item
}

#[tokio::test]
async fn the_line_that_ends_shows_its_loading_rocket_and_its_last_launch() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    // The floor is computed at the current time, so the iterations are placed around today.
    let now = Utc::now();
    let today = now.date_naive();
    let days = chrono::Duration::days;
    let current = (today - days(7), today + days(20));
    let previous = (today - days(35), today - days(8));
    for synced_work_item in [
        released_work_item_of(1, now, current.0, current.1),
        released_work_item_of(2, now, current.0, current.1),
        released_work_item_of(3, now - days(10), previous.0, previous.1),
    ] {
        synced_work_item::save(&database.pool, &synced_work_item)
            .await
            .unwrap();
    }

    let floor = get_floor(&database).await;
    let silo = &floor["line_floors"][3]["silo"];
    assert_eq!(silo["loading_rocket"]["work_item_count"], 2);
    assert_eq!(silo["loading_rocket"]["start_date"], current.0.to_string());
    assert_eq!(silo["loading_rocket"]["due_date"], current.1.to_string());
    assert_eq!(silo["loading_rocket_items"].as_array().unwrap().len(), 2);
    assert_eq!(silo["launched_rockets"].as_array().unwrap().len(), 1);
    assert_eq!(silo["launched_rockets"][0]["work_item_count"], 1);
    assert_eq!(
        silo["launched_rockets"][0]["due_date"],
        previous.1.to_string()
    );
    // A feeding line has its own silo; nothing was closed on it.
    assert_eq!(floor["line_floors"][0]["silo"]["closed_work_item_count"], 0);
    assert_eq!(floor["line_floors"][3]["silo"]["closed_work_item_count"], 3);
    assert_eq!(floor["line_floors"][3]["released_work_item_count"], 3);
    database.drop_schema().await;
}

/// An open work item carrying exactly these labels.
fn work_item_with_labels(id: i64, labels: &[&str]) -> SyncedWorkItem {
    let mut synced_work_item = synced_work_item_of(id);
    synced_work_item.work_item.labels = labels.iter().map(|label| label.to_string()).collect();
    synced_work_item.label_changes.clear();
    synced_work_item
}

#[tokio::test]
async fn only_the_features_open_at_their_source_have_a_card() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    let epic = |source_ref: &str, title: &str| FeatureAtSource {
        source_ref: source_ref.to_string(),
        title: title.to_string(),
        web_url: Some(format!("/groups/example-group/-/epics/{source_ref}")),
        state: None,
    };
    // Two work items, each naming its epic as an issue does: without a state, with a path for address.
    let mut billing = synced_work_item_of(1);
    billing.features = vec![epic("41", "Billing")];
    let mut portal = synced_work_item_of(2);
    portal.features = vec![epic("52", "Portal")];
    for synced_work_item in [&billing, &portal] {
        synced_work_item::save(&database.pool, synced_work_item)
            .await
            .unwrap();
    }
    assert_eq!(
        get_floor(&database).await["feature_progresses"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // The source says: Billing is open, and so is an epic no work item names yet.
    let open = |source_ref: &str, title: &str| FeatureAtSource {
        web_url: Some(format!(
            "https://gitlab.example/groups/example-group/-/epics/{source_ref}"
        )),
        state: Some(factory_domain::feature::FeatureState::Opened),
        ..epic(source_ref, title)
    };
    factory_store::feature::save_open(
        &database.pool,
        &[open("41", "Billing"), open("77", "Parking")],
    )
    .await
    .unwrap();
    let floor = get_floor(&database).await;
    let titles: Vec<&str> = floor["feature_progresses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|card| card["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["Billing", "Parking"]);
    assert_eq!(
        floor["feature_progresses"][0]["web_url"],
        "https://gitlab.example/groups/example-group/-/epics/41"
    );
    assert_eq!(floor["feature_progresses"][1]["open_work_item_count"], 0);

    // Saving the work item again (it names its epic without a state) keeps Billing open with its full address.
    synced_work_item::save(&database.pool, &billing)
        .await
        .unwrap();
    let floor = get_floor(&database).await;
    assert_eq!(floor["feature_progresses"].as_array().unwrap().len(), 2);
    assert_eq!(
        floor["feature_progresses"][0]["web_url"],
        "https://gitlab.example/groups/example-group/-/epics/41"
    );
    database.drop_schema().await;
}

#[tokio::test]
async fn the_floor_shows_the_spilled_items_and_the_ore() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    let mut factory = repository_factory();
    factory.lines[3].category = Some("cat::dev".to_string());
    factory.ore = true;
    for synced_work_item in [
        work_item_with_labels(1, &["dev::doing"]),
        work_item_with_labels(2, &["cat::dev", "dev::stale"]),
        work_item_with_labels(3, &["cat::support"]),
        work_item_with_labels(4, &[]),
        work_item_with_labels(5, &["cat::dev", "dev::doing"]),
    ] {
        synced_work_item::save(&database.pool, &synced_work_item)
            .await
            .unwrap();
    }

    let floor = get_json_of(&database, factory, "/api/floor").await;
    let development = &floor["line_floors"][3];
    let on_station = development["station_floors"][0]["floor_items"]
        .as_array()
        .unwrap();
    assert_eq!(on_station.len(), 1);
    assert_eq!(on_station[0]["work_item_id"], 5);
    let mut spilled: Vec<i64> = development["spilled_items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["work_item_id"].as_i64().unwrap())
        .collect();
    spilled.sort();
    assert_eq!(spilled, [1, 2]);
    // Every work item is in the project `example-group/connectors`, read through the group `example-group`.
    assert_eq!(floor["ore_patches"].as_array().unwrap().len(), 1);
    assert_eq!(floor["ore_patches"][0]["name"], "connectors");
    assert_eq!(floor["ore_patches"][0]["work_item_count"], 2);
    assert_eq!(floor["off_floor_work_item_count"], 4);
    assert_eq!(floor["open_work_item_count"], 5);
    database.drop_schema().await;
}

#[tokio::test]
async fn whether_a_work_item_was_created_by_email_is_stored_and_kept_by_the_next_save() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    let mut by_email = synced_work_item_of(1);
    by_email.work_item.created_by_email = true;
    let by_team = synced_work_item_of(2);
    for _ in 0..2 {
        for synced_work_item in [&by_email, &by_team] {
            synced_work_item::save(&database.pool, synced_work_item)
                .await
                .unwrap();
        }
    }
    let stored: Vec<(i64, bool)> = factory_store::work_item::all(&database.pool)
        .await
        .unwrap()
        .into_iter()
        .map(|item| (item.id, item.created_by_email))
        .collect();
    assert_eq!(stored, vec![(1, true), (2, false)]);
    database.drop_schema().await;
}

#[tokio::test]
async fn a_work_item_carrying_only_the_storage_label_is_kept_and_stored_on_the_floor() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    let mut synced_work_item = synced_work_item_of(9);
    synced_work_item.work_item.labels = vec!["dev::backlog".to_string(), "priority::2".to_string()];
    synced_work_item.label_changes[0].label = "dev::backlog".to_string();
    synced_work_item::save(&database.pool, &synced_work_item)
        .await
        .unwrap();

    let floor = get_floor(&database).await;
    let development = &floor["line_floors"][3];
    assert_eq!(development["storage_floor"]["work_item_count"], 1);
    assert_eq!(
        development["storage_floor"]["stored_items"][0]["work_item_id"],
        9
    );
    assert_eq!(
        development["storage_floor"]["stored_items"][0]["priority"],
        2
    );
    assert_eq!(development["station_floors"][0]["station_state"], "idle");
    assert_eq!(floor["off_floor_work_item_count"], 0);
    assert_eq!(
        floor["feature_progresses"][0]["not_started_work_item_count"],
        1
    );
    database.drop_schema().await;
}
