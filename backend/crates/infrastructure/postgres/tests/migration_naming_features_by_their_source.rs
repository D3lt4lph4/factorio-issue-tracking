//! That the migration `0010_feature_named_by_its_source.sql` loses nothing of a database filled before it, with a real
//! Postgres.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set.

#[path = "test_database/test_database.rs"]
#[expect(
    dead_code,
    reason = "each test here applies the migrations itself, in two times"
)]
mod test_database;

use std::borrow::Cow;

use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::feature::feature_state::FeatureState;
use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use factory_postgres::{PgPool, feature, feature_membership, run_migrations};
use sqlx::Executor;
use sqlx::migrate::{Migration, Migrator};

use crate::test_database::TestDatabase;

/// The number of the migration tried here.
const MIGRATION_VERSION: i64 = 10;

/// Two work items and four features. The numbers of the features follow the order in which they were first saved, which is
/// not the one of their texts; one number is missing, as after a save that was refused. No work item is in the epic 12.
const FLOOR_SAVED_BEFORE: &str = "
    INSERT INTO work_item (id, iid, project_path, title, state, web_url, created_at, updated_at) VALUES
        (101, 1, 'acme/api', 'Of two features', 'opened', 'https://gitlab.example/issues/1', now(), now()),
        (102, 2, 'acme/api', 'Of one feature', 'opened', 'https://gitlab.example/issues/2', now(), now());
    INSERT INTO feature (id, source_ref, title, web_url, state) VALUES
        (1, '9', 'Portal', 'https://gitlab.example/epics/9', 'opened'),
        (2, 'feature::Billing', 'Billing', NULL, NULL),
        (3, '10', 'Old connector', 'https://gitlab.example/epics/10', 'closed'),
        (5, '12', 'Not split yet', 'https://gitlab.example/epics/12', 'opened');
    SELECT setval('feature_id_seq', 5);
    INSERT INTO feature_membership (work_item_id, feature_id) VALUES (101, 1), (101, 3), (102, 2);
";

/// The migrations that come before the one tried here.
fn earlier_migrations() -> Migrator {
    let every_migration: Migrator = sqlx::migrate!("./migrations");
    let earlier_migrations: Vec<Migration> = every_migration
        .iter()
        .filter(|migration: &&Migration| migration.version < MIGRATION_VERSION)
        .cloned()
        .collect();
    Migrator {
        migrations: Cow::Owned(earlier_migrations),
        ..every_migration
    }
}

/// A database filled as the program did before the migration, then migrated; `None` when `TEST_DATABASE_URL` is unset.
async fn migrated_database() -> Option<TestDatabase> {
    let test_database: TestDatabase = TestDatabase::create_without_tables().await?;
    let database: &PgPool = &test_database.pool;
    earlier_migrations().run(database).await.unwrap();
    database.execute(FLOOR_SAVED_BEFORE).await.unwrap();
    run_migrations(database).await.unwrap();
    Some(test_database)
}

fn epic(id: &str, title: &str, feature_state: FeatureState) -> Feature {
    Feature {
        id: id.to_string(),
        title: title.to_string(),
        web_url: Some(format!("https://gitlab.example/epics/{id}")),
        state: Some(feature_state),
    }
}

/// What `FLOOR_SAVED_BEFORE` holds, in the order in which it was first saved.
fn features_saved_before() -> Vec<Feature> {
    vec![
        epic("9", "Portal", FeatureState::Opened),
        Feature {
            id: "feature::Billing".to_string(),
            title: "Billing".to_string(),
            web_url: None,
            state: None,
        },
        epic("10", "Old connector", FeatureState::Closed),
        epic("12", "Not split yet", FeatureState::Opened),
    ]
}

#[tokio::test]
async fn every_feature_saved_before_keeps_its_content_and_its_place() {
    let Some(test_database): Option<TestDatabase> = migrated_database().await else {
        return;
    };
    let features: Vec<Feature> = feature::all(&test_database.pool).await.unwrap();
    assert_eq!(features, features_saved_before());
    test_database.drop_schema().await;
}

#[tokio::test]
async fn every_feature_membership_saved_before_names_the_same_feature_by_its_id_at_its_source() {
    let Some(test_database): Option<TestDatabase> = migrated_database().await else {
        return;
    };
    let work_item_and_feature_ids: Vec<(i64, String)> =
        feature_membership::all(&test_database.pool)
            .await
            .unwrap()
            .into_iter()
            .map(|feature_membership: FeatureMembership| {
                (
                    feature_membership.work_item_id,
                    feature_membership.feature_id,
                )
            })
            .collect();
    assert_eq!(
        work_item_and_feature_ids,
        [
            (101, "9".to_string()),
            (101, "10".to_string()),
            (102, "feature::Billing".to_string())
        ]
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_feature_saved_before_and_read_again_is_not_kept_twice() {
    let Some(test_database): Option<TestDatabase> = migrated_database().await else {
        return;
    };
    let database: &PgPool = &test_database.pool;
    let open_epics: [Feature; 2] = [
        epic("9", "Portal", FeatureState::Opened),
        epic("12", "Not split yet", FeatureState::Opened),
    ];
    feature::save_open(database, &open_epics).await.unwrap();
    let kept_feature_count: usize = feature::all(database).await.unwrap().len();
    assert_eq!(kept_feature_count, features_saved_before().len());
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_feature_first_saved_after_the_migration_comes_last() {
    let Some(test_database): Option<TestDatabase> = migrated_database().await else {
        return;
    };
    let database: &PgPool = &test_database.pool;
    let new_epic: Feature = epic("11", "New", FeatureState::Opened);
    feature::save_open(database, std::slice::from_ref(&new_epic))
        .await
        .unwrap();
    let features: Vec<Feature> = feature::all(database).await.unwrap();
    assert_eq!(features.last(), Some(&new_epic));
    test_database.drop_schema().await;
}
