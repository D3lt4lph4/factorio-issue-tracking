use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_postgres::{PgPool, StoreError, synced_work_item};

/// One write to the copy of GitLab, seen by whoever reads the floor before the next one.
#[derive(Clone)]
pub enum FloorWrite {
    /// What a sync run does for each work item it read.
    SyncedWorkItem(Box<SyncedWorkItem>),
    /// A membership alone. The program never writes one without its work item and its feature; the database is asked to.
    FeatureMembership(FeatureMembership),
}

/// Whether the write was kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteOutcome {
    Kept,
    /// It points to something that is not kept, and the database refused it for that.
    RefusedForReference,
}

impl FloorWrite {
    /// Panics when the write fails for anything but a reference.
    pub async fn attempt(&self, database: &PgPool) -> WriteOutcome {
        let written: Result<(), sqlx::Error> = match self {
            Self::SyncedWorkItem(synced_work_item) => {
                synced_work_item::save(database, synced_work_item)
                    .await
                    .map_err(database_error)
            }
            Self::FeatureMembership(feature_membership) => {
                insert_feature_membership(database, feature_membership).await
            }
        };
        match written {
            Ok(()) => WriteOutcome::Kept,
            Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation() => {
                WriteOutcome::RefusedForReference
            }
            Err(error) => panic!("a write failed for another reason than a reference: {error}"),
        }
    }
}

fn database_error(store_error: StoreError) -> sqlx::Error {
    match store_error {
        StoreError::Query { source, .. } => source,
        StoreError::Connect(_) | StoreError::Migrate(_) => {
            panic!("saving a work item neither connects nor migrates: {store_error}")
        }
    }
}

async fn insert_feature_membership(
    database: &PgPool,
    feature_membership: &FeatureMembership,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO feature_membership (work_item_id, feature_id) VALUES ($1, $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(feature_membership.work_item_id)
    .bind(&feature_membership.feature_id)
    .execute(database)
    .await?;
    Ok(())
}
