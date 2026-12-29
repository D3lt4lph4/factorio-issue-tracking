//! That the made-up work items are saved all together, in a database without any, with a real Postgres.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set.

#[path = "../../infrastructure/postgres/tests/test_database/test_database.rs"]
mod test_database;

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_application::ports::sample_work_items::SampleWorkItems;
use factory_application::use_cases::commands::copy_of_gitlab::fill_with_sample_work_items::{
    PortsOfSampleWorkItems, fill_with_sample_work_items,
};
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::synced_floor::SyncedFloor;
use factory_domain::label::Label;
use factory_host::factory_yaml_file::load_floor_plan;
use factory_host::system_clock::SystemClock;
use factory_postgres::postgres_repositories::PostgresRepositories;
use factory_postgres::{PgPool, synced_floor};
use factory_sample::SampleScenario;

use crate::test_database::TestDatabase;

/// The database refuses a label change of a work item it does not hold.
const UNKNOWN_WORK_ITEM_ID: i64 = -1;

/// The usual sample, but the database refuses the work item in its middle.
struct SampleRefusedHalfway;

impl SampleWorkItems for SampleRefusedHalfway {
    fn made_up_for(&self, floor_plan: &FloorPlan, now: DateTime<Utc>) -> Vec<SyncedWorkItem> {
        let mut made_up_work_items: Vec<SyncedWorkItem> =
            SampleScenario.made_up_for(floor_plan, now);
        let middle_index: usize = made_up_work_items.len() / 2;
        made_up_work_items[middle_index]
            .label_changes
            .push(LabelChange {
                work_item_id: UNKNOWN_WORK_ITEM_ID,
                label: Label::from("dev::doing"),
                action: LabelAction::Added,
                changed_at: now,
            });
        made_up_work_items
    }
}

/// What a start of the program does with this sample; how many work items it saved.
async fn fill_with(
    sample_work_items: &dyn SampleWorkItems,
    database: &PgPool,
) -> Result<usize, RepositoryError> {
    let file_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
    fill_with_sample_work_items(
        PortsOfSampleWorkItems {
            sample_work_items,
            synced_work_items: &PostgresRepositories::new(database.clone()),
            clock: &SystemClock,
        },
        &load_floor_plan(&file_path).unwrap(),
    )
    .await
}

#[tokio::test]
async fn a_sample_that_fails_halfway_leaves_nothing_stored() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    assert!(fill_with(&SampleRefusedHalfway, pool).await.is_err());
    let synced_floor: SyncedFloor = synced_floor::load(pool).await.unwrap();
    assert!(synced_floor.work_items.is_empty());
    assert!(synced_floor.features.is_empty());
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_start_after_a_sample_that_failed_halfway_saves_it_whole() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    assert!(fill_with(&SampleRefusedHalfway, pool).await.is_err());
    let saved_work_item_count: usize = fill_with(&SampleScenario, pool).await.unwrap();
    assert!(saved_work_item_count > 0);
    let synced_floor: SyncedFloor = synced_floor::load(pool).await.unwrap();
    assert_eq!(synced_floor.work_items.len(), saved_work_item_count);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn of_two_fills_at_the_same_moment_only_one_saves() {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let pool: &PgPool = &test_database.pool;
    let (one_fill, other_fill): (
        Result<usize, RepositoryError>,
        Result<usize, RepositoryError>,
    ) = tokio::join!(
        fill_with(&SampleScenario, pool),
        fill_with(&SampleScenario, pool)
    );
    let saved_work_item_counts: [usize; 2] = [one_fill.unwrap(), other_fill.unwrap()];
    let saving_fill_count: usize = saved_work_item_counts
        .iter()
        .filter(|saved_work_item_count: &&usize| **saved_work_item_count > 0)
        .count();
    assert_eq!(saving_fill_count, 1);
    test_database.drop_schema().await;
}
