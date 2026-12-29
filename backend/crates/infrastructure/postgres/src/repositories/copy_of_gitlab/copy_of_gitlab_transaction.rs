use factory_application::ports::repositories::copy_of_gitlab_transaction::CopyOfGitlabTransaction;
use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use futures::future::{BoxFuture, FutureExt, TryFutureExt};
use sqlx::{PgPool, Postgres, Transaction};

use crate::error::StoreError;
use crate::repositories::copy_of_gitlab::feature;
use crate::repositories::copy_of_gitlab::synced_work_item;

/// One transaction of Postgres; dropped before `commit`, it is rolled back.
pub(crate) struct PostgresCopyOfGitlabTransaction {
    transaction: Transaction<'static, Postgres>,
}

impl PostgresCopyOfGitlabTransaction {
    pub(crate) async fn begin(database: &PgPool) -> Result<Self, StoreError> {
        let transaction: Transaction<'static, Postgres> = database.begin().await.map_err(
            StoreError::while_doing("starting to change the synced work items"),
        )?;
        Ok(Self { transaction })
    }
}

impl CopyOfGitlabTransaction for PostgresCopyOfGitlabTransaction {
    fn no_work_item_is_stored(&mut self) -> BoxFuture<'_, Result<bool, RepositoryError>> {
        synced_work_item::none_is_stored(&mut self.transaction)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn synced_work_item(
        &mut self,
        work_item_id: i64,
    ) -> BoxFuture<'_, Result<Option<SyncedWorkItem>, RepositoryError>> {
        synced_work_item::with_id(&mut self.transaction, work_item_id)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn features<'a>(
        &'a mut self,
        feature_ids: &'a [&'a str],
    ) -> BoxFuture<'a, Result<Vec<Feature>, RepositoryError>> {
        feature::with_ids(&mut self.transaction, feature_ids)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn save_synced_work_item<'a>(
        &'a mut self,
        synced_work_item: &'a SyncedWorkItem,
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        synced_work_item::save(&mut self.transaction, synced_work_item)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn save_features<'a>(
        &'a mut self,
        features: &'a [Feature],
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        feature::save(&mut self.transaction, features)
            .map_err(RepositoryError::from)
            .boxed()
    }

    fn commit<'a>(self: Box<Self>) -> BoxFuture<'a, Result<(), RepositoryError>>
    where
        Self: 'a,
    {
        self.transaction
            .commit()
            .map_err(StoreError::while_doing(
                "committing a change of the synced work items",
            ))
            .map_err(RepositoryError::from)
            .boxed()
    }
}
