//! That the made-up work items are saved all together, in a database without any, with a real Postgres.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set.

#[path = "../../infrastructure/postgres/tests/test_database/stored_floor.rs"]
mod stored_floor;
#[path = "../../infrastructure/postgres/tests/test_database/test_database.rs"]
mod test_database;

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_application::ports::sample_work_items::{MadeUpFloor, SampleWorkItems};
use factory_application::use_cases::commands::copy_of_gitlab::fill_with_sample_work_items::{
    PortsOfSampleWorkItems, fill_with_sample_work_items,
};
use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::synced_floor::SyncedFloor;
use factory_host::factory_yaml_file::load_floor_plan;
use factory_host::system_clock::SystemClock;
use factory_postgres::PgPool;
use factory_postgres::postgres_repositories::PostgresRepositories;
use factory_sample::SampleScenario;

use crate::stored_floor::stored_floor;
use crate::test_database::TestDatabase;

/// The database refuses a membership in a feature it does not hold.
const UNKNOWN_FEATURE_ID: &str = "not-of-the-sample";

/// The usual sample, but the database refuses the work item in its middle.
struct SampleRefusedHalfway;

impl SampleWorkItems for SampleRefusedHalfway {
    fn made_up_for(&self, floor_plan: &FloorPlan, now: DateTime<Utc>) -> MadeUpFloor {
        let mut made_up_floor: MadeUpFloor = SampleScenario.made_up_for(floor_plan, now);
        let middle_index: usize = made_up_floor.synced_work_items.len() / 2;
        made_up_floor.synced_work_items[middle_index]
            .feature_memberships
            .push(FeatureMembership {
                feature_id: UNKNOWN_FEATURE_ID.to_string(),
            });
        made_up_floor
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
    let synced_floor: SyncedFloor = stored_floor(pool).await;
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
    let synced_floor: SyncedFloor = stored_floor(pool).await;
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
