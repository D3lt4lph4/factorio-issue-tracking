//! A sync run whose end the database refuses, and two ends of one run, with a real Postgres.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set.

#[path = "../../infrastructure/postgres/tests/test_database/test_database.rs"]
mod test_database;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, Response, StatusCode};
use factory_application::ports::gitlab::gitlab_read_error::GitlabReadError;
use factory_application::ports::gitlab::gitlab_reader::{GitlabReader, Issue};
use factory_application::ports::machine::pause::Pause;
use factory_application::ports::repositories::sync_run_repository::SyncRunStart;
use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use factory_domain::aggregates::sync_run::sync_state::SyncState;
use factory_domain::aggregates::synced_work_item::label_change::LabelChange;
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::what_to_read_from_gitlab::IssuesToRead;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use factory_floor_configuration_document::json_document::document_of;
use factory_host::factory_yaml_file::load_floor_configuration;
use factory_host::system_clock::SystemClock;
use factory_interface::http::app_state::AppState;
use factory_interface::http::router::router;
use factory_postgres::postgres_repositories::PostgresRepositories;
use factory_postgres::{PgPool, StoreError, floor_configuration, sync_run};
use futures::future::{BoxFuture, FutureExt};
use sqlx::Executor;
use tokio::sync::Barrier;
use tokio::task::JoinHandle;
use tower::ServiceExt;

use crate::test_database::TestDatabase;

const FAILURE_MESSAGE: &str = "GitLab did not answer";
const NO_COUNT: SyncCounts = SyncCounts {
    work_item_count: 0,
    label_change_count: 0,
    merge_request_count: 0,
};
/// Refuses each end of a run; `refused_end` counts them, though what is refused is undone.
const REFUSE_EVERY_END: &str = "
    CREATE SEQUENCE refused_end;
    CREATE FUNCTION refuse_end() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
        PERFORM nextval('refused_end');
        RAISE EXCEPTION 'the end is refused';
    END $$;
    CREATE TRIGGER refuse_end BEFORE UPDATE ON sync_run FOR EACH ROW EXECUTE FUNCTION refuse_end()";
const REFUSE_THE_FIRST_END: &str = "
    CREATE SEQUENCE asked_end;
    CREATE FUNCTION refuse_first_end() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
        IF nextval('asked_end') = 1 THEN RAISE EXCEPTION 'the first end is refused'; END IF;
        RETURN NEW;
    END $$;
    CREATE TRIGGER refuse_first_end BEFORE UPDATE ON sync_run FOR EACH ROW EXECUTE FUNCTION refuse_first_end()";
const ACCEPT_EVERY_END: &str = "DROP TRIGGER refuse_end ON sync_run";
/// The first try and the three after it.
const TRY_COUNT: i64 = 4;

/// A GitLab without an issue: a sync of it ends at once.
struct NoIssue;

impl GitlabReader for NoIssue {
    fn changed_issues<'a>(
        &'a self,
        _issues_to_read: &'a [IssuesToRead],
        _feature_source: &'a FeatureSourcePlan,
    ) -> BoxFuture<'a, Result<Vec<Issue>, GitlabReadError>> {
        async { Ok(vec![]) }.boxed()
    }

    fn label_changes<'a>(
        &'a self,
        _work_item: &'a WorkItem,
    ) -> BoxFuture<'a, Result<Vec<LabelChange>, GitlabReadError>> {
        unimplemented!("there is no issue")
    }

    fn merge_requests<'a>(
        &'a self,
        _work_item: &'a WorkItem,
    ) -> BoxFuture<'a, Result<Vec<MergeRequest>, GitlabReadError>> {
        unimplemented!("there is no issue")
    }
}

/// So that a test does not wait between two tries.
struct NoPause;

impl Pause for NoPause {
    fn wait(&self, _duration: Duration) -> BoxFuture<'_, ()> {
        async {}.boxed()
    }
}

/// The routes of a program that starts on this database, with the configuration of the repository.
async fn started_app(pool: &PgPool) -> Router {
    let file_path: std::path::PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
    let document: String = document_of(&load_floor_configuration(&file_path).unwrap());
    floor_configuration::save(pool, &document).await.unwrap();
    router(AppState {
        floor_configurations: Arc::new(PostgresRepositories::new(pool.clone())),
        copy_of_gitlab_repositories: PostgresRepositories::of_copy_of_gitlab(pool.clone()),
        gitlab_reader: Some(Arc::new(NoIssue)),
        clock: Arc::new(SystemClock),
        pause: Arc::new(NoPause),
        performed_sync_run: Arc::default(),
    })
}

/// What `POST /api/sync` answers: 202 when a run started, 200 when one was running.
async fn status_of_asked_sync(app: &Router) -> StatusCode {
    let request: Request<Body> = Request::post("/api/sync").body(Body::empty()).unwrap();
    let response: Response<Body> = app.clone().oneshot(request).await.unwrap();
    response.status()
}

/// Waits until this many ends were refused.
async fn wait_for_refused_ends(pool: &PgPool, refused_end_count: i64) {
    let every_end_is_refused = async {
        loop {
            let last_refused_end: Option<i64> =
                sqlx::query_scalar("SELECT pg_sequence_last_value('refused_end')")
                    .fetch_one(pool)
                    .await
                    .unwrap();
            if last_refused_end == Some(refused_end_count) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(60), every_end_is_refused)
        .await
        .expect("the program tries to record the end as often as it says");
}

async fn latest_sync_run_once_ended(pool: &PgPool) -> SyncRun {
    let end_of_latest_sync_run = async {
        loop {
            let latest_sync_run: SyncRun = sync_run::latest(pool).await.unwrap().unwrap();
            if latest_sync_run.state != SyncState::Running {
                return latest_sync_run;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(60), end_of_latest_sync_run)
        .await
        .expect("the run ends")
}

/// The state of each run, in the order in which they started.
async fn states_of_sync_runs(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT state FROM sync_run ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// A program whose first run has ended, and whose end the database refused at every try.
async fn app_with_an_interrupted_run(pool: &PgPool) -> Router {
    pool.execute(REFUSE_EVERY_END).await.unwrap();
    let app: Router = started_app(pool).await;
    assert_eq!(status_of_asked_sync(&app).await, StatusCode::ACCEPTED);
    wait_for_refused_ends(pool, TRY_COUNT).await;
    assert_eq!(states_of_sync_runs(pool).await, ["running"]);
    pool.execute(ACCEPT_EVERY_END).await.unwrap();
    app
}

/// Asks until the program performs the interrupted run no more: its task ends just after its last try.
async fn ask_until_a_run_starts(app: &Router) {
    let started_run = async {
        while status_of_asked_sync(app).await != StatusCode::ACCEPTED {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(60), started_run)
        .await
        .expect("a run starts");
}

#[tokio::test]
async fn asking_for_a_sync_fails_the_run_whose_end_was_refused_and_performs_another() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let app: Router = app_with_an_interrupted_run(pool).await;
    ask_until_a_run_starts(&app).await;
    latest_sync_run_once_ended(pool).await;
    assert_eq!(states_of_sync_runs(pool).await, ["failed", "succeeded"]);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn an_end_refused_once_is_recorded_at_the_next_try() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    pool.execute(REFUSE_THE_FIRST_END).await.unwrap();
    let app: Router = started_app(pool).await;
    status_of_asked_sync(&app).await;
    let sync_run: SyncRun = latest_sync_run_once_ended(pool).await;
    assert_eq!(sync_run.state, SyncState::Succeeded);
    test_database.drop_schema().await;
}

/// Starts a run, which nothing performs.
async fn noted_sync_run(pool: &PgPool) -> SyncRun {
    match sync_run::start(pool).await.unwrap() {
        SyncRunStart::Started(sync_run) => sync_run,
        SyncRunStart::AlreadyRunning(_) => panic!("a run starts once none runs"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn of_two_syncs_asked_for_at_once_after_an_interrupted_run_only_one_starts() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let app: Router = started_app(pool).await;
    noted_sync_run(pool).await;
    // The run that starts cannot end, so that the other caller finds it running.
    pool.execute(
        "CREATE FUNCTION wait_before_end() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
             IF NEW.state = 'succeeded' THEN PERFORM pg_sleep(1); END IF;
             RETURN NEW;
         END $$;
         CREATE TRIGGER wait_before_end BEFORE UPDATE ON sync_run FOR EACH ROW EXECUTE FUNCTION wait_before_end()",
    )
    .await
    .unwrap();
    let (one_status, other_status): (StatusCode, StatusCode) =
        tokio::join!(status_of_asked_sync(&app), status_of_asked_sync(&app));
    let mut statuses: [StatusCode; 2] = [one_status, other_status];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::ACCEPTED]);
    latest_sync_run_once_ended(pool).await;
    assert_eq!(states_of_sync_runs(pool).await, ["failed", "succeeded"]);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_late_end_leaves_a_failed_run_as_it_is() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let sync_run: SyncRun = noted_sync_run(pool).await;
    let failed_sync_run: SyncRun = sync_run::finish_failed(pool, sync_run.id, FAILURE_MESSAGE)
        .await
        .unwrap();
    let late_answer: SyncRun = sync_run::finish_succeeded(pool, sync_run.id, NO_COUNT)
        .await
        .unwrap();
    assert_eq!(late_answer, failed_sync_run);
    assert_eq!(sync_run::latest(pool).await.unwrap(), Some(failed_sync_run));
    test_database.drop_schema().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn of_a_success_and_a_failure_recorded_at_the_same_moment_the_first_stays() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let sync_run_id: i64 = noted_sync_run(&test_database.pool).await.id;
    let both_are_ready: Arc<Barrier> = Arc::new(Barrier::new(2));
    let (pool, is_ready): (PgPool, Arc<Barrier>) =
        (test_database.pool.clone(), both_are_ready.clone());
    let success: JoinHandle<Result<SyncRun, StoreError>> = tokio::spawn(async move {
        is_ready.wait().await;
        sync_run::finish_succeeded(&pool, sync_run_id, NO_COUNT).await
    });
    let (pool, is_ready): (PgPool, Arc<Barrier>) = (test_database.pool.clone(), both_are_ready);
    let failure: JoinHandle<Result<SyncRun, StoreError>> = tokio::spawn(async move {
        is_ready.wait().await;
        sync_run::finish_failed(&pool, sync_run_id, FAILURE_MESSAGE).await
    });
    let answer_to_success: SyncRun = success.await.unwrap().unwrap();
    let answer_to_failure: SyncRun = failure.await.unwrap().unwrap();
    assert_eq!(answer_to_success, answer_to_failure);
    test_database.drop_schema().await;
}
