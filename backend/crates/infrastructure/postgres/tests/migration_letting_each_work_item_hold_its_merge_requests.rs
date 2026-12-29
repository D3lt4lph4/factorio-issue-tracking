//! What a database filled before the migration `0011_merge_request_held_by_each_work_item.sql` holds after it, with a real
//! Postgres.
//! Skipped (each test passes without doing anything) unless `TEST_DATABASE_URL` is set.

#[path = "test_database/database_filled_before_migration.rs"]
mod database_filled_before_migration;
#[path = "test_database/stored_floor.rs"]
mod stored_floor;
#[path = "test_database/test_database.rs"]
#[expect(
    dead_code,
    reason = "each test here applies the migrations itself, in two times"
)]
mod test_database;

use chrono::{DateTime, TimeZone, Utc};
use factory_application::use_cases::commands::copy_of_gitlab::save_synced_work_item::save_synced_work_item;
use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_domain::aggregates::synced_work_item::label_change::LabelAction;
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::ReadingOfWorkItem;
use factory_domain::computed::synced_floor::SyncedFloor;
use factory_domain::computed::synced_floor::feature_membership_of_work_item::FeatureMembershipOfWorkItem;
use factory_domain::computed::synced_floor::label_change_of_work_item::LabelChangeOfWorkItem;
use factory_domain::computed::synced_floor::merge_request_of_work_item::MergeRequestOfWorkItem;
use factory_domain::label::Label;
use factory_postgres::postgres_repositories::PostgresRepositories;
use factory_postgres::{PgPool, gitlab_scope_part};

use crate::database_filled_before_migration::database_filled_before_migration;
use crate::stored_floor::stored_floor;
use crate::test_database::TestDatabase;

/// The number of the migration tried here.
const MIGRATION_VERSION: i64 = 11;

const FIRST_WORK_ITEM_ID: i64 = 101;
const SECOND_WORK_ITEM_ID: i64 = 102;
/// Linked to both work items. The second was read last, so the row says the second.
const SHARED_MERGE_REQUEST_ID: i64 = 1001;
const MERGE_REQUEST_ID_OF_FIRST: i64 = 1002;

/// Two work items of one feature, with their history, and three merge requests: the shared one, one of the first work item
/// alone, and one of no work item. A group and a project were read.
const FLOOR_SAVED_BEFORE: &str = "
    INSERT INTO work_item (id, iid, project_path, title, state, web_url, created_at, updated_at) VALUES
        (101, 1, 'acme/api', 'First', 'opened', 'https://gitlab.example/issues/1', '2026-12-01T09:00Z', '2026-12-02T09:00Z'),
        (102, 2, 'acme/api', 'Second', 'opened', 'https://gitlab.example/issues/2', '2026-12-01T09:00Z', '2026-12-02T09:00Z');
    INSERT INTO feature (id, title) VALUES ('9', 'Portal');
    INSERT INTO feature_membership (work_item_id, feature_id) VALUES (101, '9'), (102, '9');
    INSERT INTO label_change (work_item_id, label, action, changed_at) VALUES
        (101, 'dev::doing', 'added', '2026-12-01T09:00Z'),
        (101, 'dev::doing', 'removed', '2026-12-02T09:00Z'),
        (102, 'dev::doing', 'added', '2026-12-01T09:00Z');
    INSERT INTO merge_request (id, iid, repository, work_item_id, title, state, web_url, created_at, updated_at) VALUES
        (1001, 1, 'acme/web', 102, 'Of both', 'opened', 'https://gitlab.example/mr/1', '2026-12-01T09:00Z', '2026-12-02T09:00Z'),
        (1002, 2, 'acme/web', 101, 'Of the first', 'merged', 'https://gitlab.example/mr/2', '2026-12-01T09:00Z', '2026-12-02T09:00Z'),
        (1003, 3, 'acme/web', NULL, 'Of none', 'opened', 'https://gitlab.example/mr/3', '2026-12-01T09:00Z', '2026-12-02T09:00Z');
    INSERT INTO merge_request_reviewer (merge_request_id, username) VALUES
        (1001, 'user-b'), (1001, 'user-a'), (1002, 'user-a'), (1003, 'user-c');
    INSERT INTO gitlab_scope_part (kind, path, last_read_at) VALUES
        ('group', 'acme', '2026-12-10T08:00Z'), ('project', 'other/tool', '2026-12-10T08:00Z');
";

async fn migrated_database() -> Option<TestDatabase> {
    database_filled_before_migration(MIGRATION_VERSION, FLOOR_SAVED_BEFORE).await
}

/// 9:00 UTC on that day of December 2026.
fn december(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, 9, 0, 0).unwrap()
}

/// A merge request as the floor saved before holds it.
struct ExpectedMergeRequest {
    id: i64,
    title: &'static str,
    state: &'static str,
    reviewers: &'static [&'static str],
}

impl ExpectedMergeRequest {
    fn merge_request(&self) -> MergeRequest {
        let iid: i64 = self.id - 1000;
        MergeRequest {
            id: self.id,
            iid,
            repository: "acme/web".to_string(),
            title: self.title.to_string(),
            state: self.state.to_string(),
            web_url: format!("https://gitlab.example/mr/{iid}"),
            reviewers: self.reviewers.iter().map(ToString::to_string).collect(),
            created_at: december(1),
            updated_at: december(2),
            merged_at: None,
        }
    }
}

fn shared_merge_request() -> MergeRequest {
    ExpectedMergeRequest {
        id: SHARED_MERGE_REQUEST_ID,
        title: "Of both",
        state: "opened",
        reviewers: &["user-a", "user-b"],
    }
    .merge_request()
}

fn merge_request_of_first() -> MergeRequest {
    ExpectedMergeRequest {
        id: MERGE_REQUEST_ID_OF_FIRST,
        title: "Of the first",
        state: "merged",
        reviewers: &["user-a"],
    }
    .merge_request()
}

/// The merge requests kept, each with the work item that holds it.
async fn held_merge_requests(test_database: &TestDatabase) -> Vec<(i64, MergeRequest)> {
    stored_floor(&test_database.pool)
        .await
        .merge_requests
        .into_iter()
        .map(|merge_request_of_work_item: MergeRequestOfWorkItem| {
            (
                merge_request_of_work_item.work_item_id,
                merge_request_of_work_item.merge_request,
            )
        })
        .collect()
}

#[tokio::test]
async fn every_merge_request_of_a_work_item_stays_with_it_and_keeps_its_reviewers() {
    let Some(test_database): Option<TestDatabase> = migrated_database().await else {
        return;
    };
    assert_eq!(
        held_merge_requests(&test_database).await,
        [
            (FIRST_WORK_ITEM_ID, merge_request_of_first()),
            (SECOND_WORK_ITEM_ID, shared_merge_request())
        ]
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn a_merge_request_of_no_work_item_goes_with_its_reviewers() {
    let Some(test_database): Option<TestDatabase> = migrated_database().await else {
        return;
    };
    let unlinked_row_count: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM merge_request WHERE id = 1003)
              + (SELECT count(*) FROM merge_request_reviewer WHERE merge_request_id = 1003)",
    )
    .fetch_one(&test_database.pool)
    .await
    .unwrap();
    assert_eq!(unlinked_row_count, 0);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn every_work_item_keeps_its_history_and_its_feature() {
    let Some(test_database): Option<TestDatabase> = migrated_database().await else {
        return;
    };
    let synced_floor: SyncedFloor = stored_floor(&test_database.pool).await;
    let work_item_ids: Vec<i64> = synced_floor
        .work_items
        .iter()
        .map(|work_item: &WorkItem| work_item.id)
        .collect();
    assert_eq!(work_item_ids, [FIRST_WORK_ITEM_ID, SECOND_WORK_ITEM_ID]);
    let label_actions: Vec<(i64, LabelAction)> = synced_floor
        .label_changes
        .iter()
        .map(|label_change_of_work_item: &LabelChangeOfWorkItem| {
            (
                label_change_of_work_item.work_item_id,
                label_change_of_work_item.label_change.action,
            )
        })
        .collect();
    assert_eq!(
        label_actions,
        [
            (FIRST_WORK_ITEM_ID, LabelAction::Added),
            (FIRST_WORK_ITEM_ID, LabelAction::Removed),
            (SECOND_WORK_ITEM_ID, LabelAction::Added)
        ]
    );
    let member_ids: Vec<i64> = synced_floor
        .feature_memberships
        .iter()
        .map(
            |feature_membership_of_work_item: &FeatureMembershipOfWorkItem| {
                feature_membership_of_work_item.work_item_id
            },
        )
        .collect();
    assert_eq!(member_ids, [FIRST_WORK_ITEM_ID, SECOND_WORK_ITEM_ID]);
    assert_eq!(synced_floor.features.len(), 1);
    test_database.drop_schema().await;
}

#[tokio::test]
async fn every_group_and_project_read_before_is_to_be_read_whole_again() {
    let Some(test_database): Option<TestDatabase> = migrated_database().await else {
        return;
    };
    for gitlab_scope_part in [
        GitlabScopePart::Group {
            path: "acme".to_string(),
        },
        GitlabScopePart::Project {
            path: "other/tool".to_string(),
        },
    ] {
        let last_read_at: Option<DateTime<Utc>> =
            gitlab_scope_part::last_read_at(&test_database.pool, &gitlab_scope_part)
                .await
                .unwrap();
        assert_eq!(last_read_at, None);
    }
    test_database.drop_schema().await;
}

/// The first work item as GitLab tells it now: linked to the shared merge request, whose link was lost. The label of its
/// history was deleted there, so GitLab no longer tells its changes.
fn reading_of_first_work_item() -> ReadingOfWorkItem {
    ReadingOfWorkItem {
        work_item: WorkItem {
            id: FIRST_WORK_ITEM_ID,
            iid: 1,
            project_path: "acme/api".to_string(),
            title: "First".to_string(),
            description: None,
            state: "opened".to_string(),
            web_url: "https://gitlab.example/issues/1".to_string(),
            assignees: vec![],
            iteration: None,
            start_date: None,
            due_date: None,
            created_at: december(1),
            updated_at: december(2),
            closed_at: None,
            labels: vec![Label::from("dev::review")],
            created_by_email: false,
        },
        features: vec![Feature {
            id: "9".to_string(),
            title: "Portal".to_string(),
            web_url: None,
            state: None,
        }],
        label_changes: vec![],
        merge_requests: vec![shared_merge_request()],
    }
}

/// What the sync that follows the migration does.
async fn read_first_work_item_again(pool: &PgPool) {
    save_synced_work_item(
        &PostgresRepositories::new(pool.clone()),
        &reading_of_first_work_item(),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn a_merge_request_lost_to_another_work_item_comes_back_when_its_work_item_is_read_again() {
    let Some(test_database): Option<TestDatabase> = migrated_database().await else {
        return;
    };
    read_first_work_item_again(&test_database.pool).await;
    assert_eq!(
        held_merge_requests(&test_database).await,
        [
            (FIRST_WORK_ITEM_ID, shared_merge_request()),
            (FIRST_WORK_ITEM_ID, merge_request_of_first()),
            (SECOND_WORK_ITEM_ID, shared_merge_request())
        ]
    );
    test_database.drop_schema().await;
}

#[tokio::test]
async fn the_history_gitlab_no_longer_tells_stays_when_the_work_item_is_read_again() {
    let Some(test_database): Option<TestDatabase> = migrated_database().await else {
        return;
    };
    read_first_work_item_again(&test_database.pool).await;
    let label_change_count_of_first: usize = stored_floor(&test_database.pool)
        .await
        .label_changes
        .iter()
        .filter(|label_change_of_work_item: &&LabelChangeOfWorkItem| {
            label_change_of_work_item.work_item_id == FIRST_WORK_ITEM_ID
        })
        .count();
    assert_eq!(label_change_count_of_first, 2);
    test_database.drop_schema().await;
}
