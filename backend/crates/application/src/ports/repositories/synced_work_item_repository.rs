use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_domain::computed::synced_floor::SyncedFloor;
use futures::future::BoxFuture;

use crate::ports::repositories::repository_error::RepositoryError;

/// The work items copied from GitLab, each with what goes with it.
pub trait SyncedWorkItemRepository: Send + Sync {
    /// Whether no work item is stored.
    fn is_empty(&self) -> BoxFuture<'_, Result<bool, RepositoryError>>;

    /// Saves what was read about one work item as one, the features it names included.
    fn save<'a>(
        &'a self,
        synced_work_item: &'a SyncedWorkItem,
    ) -> BoxFuture<'a, Result<(), RepositoryError>>;

    /// Every work item with what goes with it, and every feature.
    fn synced_floor(&self) -> BoxFuture<'_, Result<SyncedFloor, RepositoryError>>;
}
