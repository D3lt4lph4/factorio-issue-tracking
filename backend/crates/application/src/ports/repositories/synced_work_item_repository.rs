use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_domain::computed::synced_floor::SyncedFloor;
use futures::future::BoxFuture;

use crate::ports::repositories::repository_error::RepositoryError;

/// The work items copied from GitLab, each with what goes with it.
pub trait SyncedWorkItemRepository: Send + Sync {
    /// Saves all these work items as one, each with what goes with it, unless a work item is stored. The look and the save
    /// are one too: a work item saved meanwhile is seen, or waits.
    fn fill_when_none_is_stored<'a>(
        &'a self,
        synced_work_items: &'a [SyncedWorkItem],
    ) -> BoxFuture<'a, Result<FillOfEmptyRepository, RepositoryError>>;

    /// Saves what was read about one work item as one, the features it names included.
    fn save<'a>(
        &'a self,
        synced_work_item: &'a SyncedWorkItem,
    ) -> BoxFuture<'a, Result<(), RepositoryError>>;

    /// Every work item with what goes with it, and every feature. They are loaded one kind after the other, and may be of
    /// different moments of a running sync: accepted for a display, by decision (`Decisions` in `model/tla/README.md`).
    fn synced_floor(&self) -> BoxFuture<'_, Result<SyncedFloor, RepositoryError>>;
}

/// What came of filling a repository that should hold no work item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FillOfEmptyRepository {
    Filled,
    /// A work item was stored, so nothing was saved.
    WorkItemsAlreadyStored,
}
