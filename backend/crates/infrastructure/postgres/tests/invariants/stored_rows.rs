use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use factory_domain::computed::synced_floor::feature_membership_of_work_item::FeatureMembershipOfWorkItem;
use factory_postgres::PgPool;

/// What the rows of the copy of GitLab point to, read from the tables one by one: a synced work item, once loaded, could not
/// show a row whose work item is not kept.
#[derive(Debug)]
pub struct StoredRows {
    pub work_item_ids: Vec<i64>,
    pub feature_ids: Vec<String>,
    /// Of each label change, the work item its row names.
    pub work_item_ids_of_label_changes: Vec<i64>,
    /// Of each merge request, the work item its row names.
    pub work_item_ids_of_merge_requests: Vec<i64>,
    pub feature_memberships: Vec<FeatureMembershipOfWorkItem>,
}

impl StoredRows {
    pub async fn load(database: &PgPool) -> Self {
        let feature_membership_rows: Vec<(i64, String)> =
            sqlx::query_as("SELECT work_item_id, feature_id FROM feature_membership")
                .fetch_all(database)
                .await
                .unwrap();
        Self {
            work_item_ids: work_item_ids_in(database, "SELECT id FROM work_item").await,
            feature_ids: sqlx::query_scalar("SELECT id FROM feature")
                .fetch_all(database)
                .await
                .unwrap(),
            work_item_ids_of_label_changes: work_item_ids_in(
                database,
                "SELECT work_item_id FROM label_change",
            )
            .await,
            work_item_ids_of_merge_requests: work_item_ids_in(
                database,
                "SELECT work_item_id FROM merge_request",
            )
            .await,
            feature_memberships: feature_membership_rows
                .into_iter()
                .map(
                    |(work_item_id, feature_id): (i64, String)| FeatureMembershipOfWorkItem {
                        work_item_id,
                        feature_membership: FeatureMembership { feature_id },
                    },
                )
                .collect(),
        }
    }
}

async fn work_item_ids_in(database: &PgPool, query: &str) -> Vec<i64> {
    sqlx::query_scalar(query).fetch_all(database).await.unwrap()
}
