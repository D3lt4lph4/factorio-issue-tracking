use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use futures::future::BoxFuture;

use crate::ports::repositories::repository_error::RepositoryError;

/// One change of the synced work items and of the features: what it saves is kept all together by `commit`, or not at all
/// when it is dropped before.
pub trait CopyOfGitlabTransaction: Send {
    /// The answer stays true until the end of the transaction: whoever else saves a work item waits.
    fn no_work_item_is_stored(&mut self) -> BoxFuture<'_, Result<bool, RepositoryError>>;

    /// `None` when the work item was never saved. One that is stays as loaded until the end of the transaction: whoever else
    /// loads it here to change it waits.
    fn synced_work_item(
        &mut self,
        work_item_id: i64,
    ) -> BoxFuture<'_, Result<Option<SyncedWorkItem>, RepositoryError>>;

    /// Those of these ids that are stored. They stay as loaded until the end of the transaction, like a synced work item.
    fn features<'a>(
        &'a mut self,
        feature_ids: &'a [&'a str],
    ) -> BoxFuture<'a, Result<Vec<Feature>, RepositoryError>>;

    /// Replaces the stored one of the same work item, if any. The features it belongs to must be saved before it.
    fn save_synced_work_item<'a>(
        &'a mut self,
        synced_work_item: &'a SyncedWorkItem,
    ) -> BoxFuture<'a, Result<(), RepositoryError>>;

    /// Replaces the stored ones of the same ids; the others stay.
    fn save_features<'a>(
        &'a mut self,
        features: &'a [Feature],
    ) -> BoxFuture<'a, Result<(), RepositoryError>>;

    fn commit<'a>(self: Box<Self>) -> BoxFuture<'a, Result<(), RepositoryError>>
    where
        Self: 'a;
}
