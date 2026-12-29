use chrono::{DateTime, TimeZone, Utc};
use factory_application::use_cases::commands::copy_of_gitlab::save_synced_work_item::save_synced_work_item;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::ReadingOfWorkItem;
use factory_domain::computed::synced_floor::feature_membership_of_work_item::FeatureMembershipOfWorkItem;
use factory_postgres::PgPool;
use factory_postgres::postgres_repositories::PostgresRepositories;
use sqlx::postgres::PgQueryResult;

/// One write to the copy of GitLab, seen by whoever reads the floor before the next one.
#[derive(Clone)]
pub enum FloorWrite {
    /// What a sync run does for each work item it read.
    ReadingOfWorkItem(Box<ReadingOfWorkItem>),
    /// A row alone, of the work item it names. The program never writes one without its work item, and has no way to say so;
    /// the database is asked to.
    LabelChangeOf { work_item_id: i64 },
    /// The same.
    MergeRequestOf { work_item_id: i64 },
    /// The same, and the program never writes one without its feature.
    FeatureMembership(FeatureMembershipOfWorkItem),
}

/// Whether the write was kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteOutcome {
    Kept,
    /// It points to something that is not kept, and the database refused it for that.
    RefusedForReference,
}

impl FloorWrite {
    /// Panics when the write fails for anything but the reference of a row alone.
    pub async fn attempt(&self, database: &PgPool) -> WriteOutcome {
        let inserted: Result<PgQueryResult, sqlx::Error> =
            match self {
                Self::ReadingOfWorkItem(reading_of_work_item) => {
                    save_synced_work_item(
                        &PostgresRepositories::new(database.clone()),
                        reading_of_work_item,
                    )
                    .await
                    .unwrap();
                    return WriteOutcome::Kept;
                }
                Self::LabelChangeOf { work_item_id } => {
                    sqlx::query(
                        "INSERT INTO label_change (work_item_id, label, action, changed_at)
                     VALUES ($1, 'place::step', 'added', $2) ON CONFLICT DO NOTHING",
                    )
                    .bind(work_item_id)
                    .bind(any_moment())
                    .execute(database)
                    .await
                }
                Self::MergeRequestOf { work_item_id } => sqlx::query(
                    "INSERT INTO merge_request (work_item_id, id, iid, repository, title, state,
                         web_url, created_at, updated_at)
                     VALUES ($1, 10, 10, 'example-group/api', 'A merge request', 'opened',
                         'https://gitlab.example/merge_requests', $2, $2)
                     ON CONFLICT DO NOTHING",
                )
                .bind(work_item_id)
                .bind(any_moment())
                .execute(database)
                .await,
                Self::FeatureMembership(feature_membership_of_work_item) => {
                    sqlx::query(
                        "INSERT INTO feature_membership (work_item_id, feature_id) VALUES ($1, $2)
                     ON CONFLICT DO NOTHING",
                    )
                    .bind(feature_membership_of_work_item.work_item_id)
                    .bind(
                        &feature_membership_of_work_item
                            .feature_membership
                            .feature_id,
                    )
                    .execute(database)
                    .await
                }
            };
        match inserted {
            Ok(_) => WriteOutcome::Kept,
            Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation() => {
                WriteOutcome::RefusedForReference
            }
            Err(error) => panic!("a write failed for another reason than a reference: {error}"),
        }
    }
}

pub fn any_moment() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0).unwrap()
}
