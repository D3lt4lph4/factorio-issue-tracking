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
use factory_store::sync_run::StartedRun;
use factory_store::{PgPool, floor_data, sync_run, synced_work_item, work_item};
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
    }
}

fn synced_of(id: i64) -> SyncedWorkItem {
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
    let synced = synced_of(7);
    synced_work_item::save(&database.pool, &synced)
        .await
        .unwrap();
    // Saving again is an update, not a duplicate.
    synced_work_item::save(&database.pool, &synced)
        .await
        .unwrap();

    let data = floor_data::load(&database.pool).await.unwrap();
    assert_eq!(data.work_items, vec![synced.work_item.clone()]);
    assert_eq!(data.label_changes, synced.label_changes);
    assert_eq!(data.merge_requests, synced.merge_requests);
    assert_eq!(data.features.len(), 1);
    assert_eq!(data.features[0].title, "Billing");
    assert_eq!(data.feature_memberships.len(), 1);
    assert_eq!(data.feature_memberships[0].work_item_id, 7);
    assert_eq!(work_item::count(&database.pool).await.unwrap(), 1);
    database.drop_schema().await;
}

#[tokio::test]
async fn a_changed_work_item_replaces_its_features_and_keeps_its_history() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    synced_work_item::save(&database.pool, &synced_of(7))
        .await
        .unwrap();
    let mut changed = synced_of(7);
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

    let data = floor_data::load(&database.pool).await.unwrap();
    assert_eq!(data.work_items[0].title, "TASK-7 Renamed");
    assert!(data.feature_memberships.is_empty());
    assert_eq!(data.label_changes.len(), 2);
    assert_eq!(data.label_changes[1].action, LabelAction::Removed);
    database.drop_schema().await;
}

#[tokio::test]
async fn only_one_sync_run_runs_at_a_time() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    let pool = &database.pool;
    assert_eq!(sync_run::latest(pool).await.unwrap(), None);
    let StartedRun::Started(first) = sync_run::start(pool).await.unwrap() else {
        panic!("the first run must start");
    };
    assert_eq!(first.state, SyncState::Running);
    let StartedRun::AlreadyRunning(reported) = sync_run::start(pool).await.unwrap() else {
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

    let StartedRun::Started(second) = sync_run::start(pool).await.unwrap() else {
        panic!("a new run starts once none runs");
    };
    let failed = sync_run::finish_failed(pool, second.id, "boom")
        .await
        .unwrap();
    assert_eq!(failed.state, SyncState::Failed);
    assert_eq!(failed.error_message.as_deref(), Some("boom"));
    assert_eq!(sync_run::latest(pool).await.unwrap().unwrap().id, second.id);

    let StartedRun::Started(third) = sync_run::start(pool).await.unwrap() else {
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

    let StartedRun::Started(first) = sync_run::start(pool).await.unwrap() else {
        panic!("the first run must start");
    };
    sync_run::finish_succeeded(pool, first.id, SyncCounts::default())
        .await
        .unwrap();
    let StartedRun::Started(second) = sync_run::start(pool).await.unwrap() else {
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

    async fn label_changes(&self, item: &WorkItem) -> Result<Vec<LabelChange>, GitlabError> {
        Ok(synced_of(item.id).label_changes)
    }

    async fn merge_requests(&self, item: &WorkItem) -> Result<Vec<MergeRequest>, GitlabError> {
        Ok(synced_of(item.id).merge_requests)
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
    let app = router(AppState {
        factory: Arc::new(repository_factory()),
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
    assert_eq!(floor["released"], 0);
    assert_eq!(floor["lines"].as_array().unwrap().len(), 4);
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
    assert_eq!(floor["released"], 6);
    assert_eq!(floor["lines"][3]["released"], 6);
    assert_eq!(floor["lines"][0]["released"], 0);
    assert_eq!(floor["off_floor"], 0);
    let review = floor["lines"][3]["stations"][1].clone();
    assert_eq!(review["step_label"], "dev::review");
    assert_eq!(review["items"].as_array().unwrap().len(), 7);
    assert_eq!(review["lacking_requirement"], 3);
    assert_eq!(floor["lines"][0]["exits"][0]["count"], 2);
    assert_eq!(floor["features"].as_array().unwrap().len(), 3);
    // Ages are relative to now: the oldest item of "doing" is about 11 working days in.
    let doing_days = floor["lines"][3]["stations"][0]["items"][0]["days_in_step"]
        .as_f64()
        .unwrap();
    assert!(doing_days > 10.0 && doing_days < 12.0, "{doing_days}");
    let storage = &floor["lines"][3]["storage"];
    assert_eq!(storage["count"], 40);
    assert_eq!(storage["capacity"], 150);
    assert_eq!(storage["items"][0]["priority"], 1);
    database.drop_schema().await;
}

#[tokio::test]
async fn a_work_item_carrying_only_the_storage_label_is_kept_and_stored_on_the_floor() {
    let Some(database) = TestDatabase::create().await else {
        return;
    };
    let mut synced = synced_of(9);
    synced.work_item.labels = vec!["dev::backlog".to_string(), "priority::2".to_string()];
    synced.label_changes[0].label = "dev::backlog".to_string();
    synced_work_item::save(&database.pool, &synced)
        .await
        .unwrap();

    let floor = get_floor(&database).await;
    let development = &floor["lines"][3];
    assert_eq!(development["storage"]["count"], 1);
    assert_eq!(development["storage"]["items"][0]["work_item_id"], 9);
    assert_eq!(development["storage"]["items"][0]["priority"], 2);
    assert_eq!(development["stations"][0]["state"], "idle");
    assert_eq!(floor["off_floor"], 0);
    assert_eq!(floor["features"][0]["not_started"], 1);
    database.drop_schema().await;
}
