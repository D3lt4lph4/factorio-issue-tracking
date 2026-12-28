use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;

use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::synced_work_item_repository::SyncedWorkItemRepository;

/// Saves what a sync run read about one work item, the features it names included.
pub async fn save_synced_work_item(
    synced_work_items: &dyn SyncedWorkItemRepository,
    synced_work_item: &SyncedWorkItem,
) -> Result<(), RepositoryError> {
    synced_work_items.save(synced_work_item).await
}
