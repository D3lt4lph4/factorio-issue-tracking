use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_domain::computed::floor_plan::FloorPlan;

use crate::ports::machine::clock::Clock;
use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::synced_work_item_repository::{
    FillOfEmptyRepository, SyncedWorkItemRepository,
};
use crate::ports::sample_work_items::SampleWorkItems;

/// Where the made-up work items come from, where they are saved, and the moment they are made up for.
pub struct PortsOfSampleWorkItems<'a> {
    pub sample_work_items: &'a dyn SampleWorkItems,
    pub synced_work_items: &'a dyn SyncedWorkItemRepository,
    pub clock: &'a dyn Clock,
}

/// Fills an empty database with the made-up floor of this configuration, whole or not at all; saves nothing when it holds
/// a work item.
/// Returns how many work items it saved.
pub async fn fill_with_sample_work_items(
    ports_of_sample_work_items: PortsOfSampleWorkItems<'_>,
    floor_plan: &FloorPlan,
) -> Result<usize, RepositoryError> {
    let PortsOfSampleWorkItems {
        sample_work_items,
        synced_work_items,
        clock,
    }: PortsOfSampleWorkItems<'_> = ports_of_sample_work_items;
    let made_up_work_items: Vec<SyncedWorkItem> =
        sample_work_items.made_up_for(floor_plan, clock.now());
    match synced_work_items
        .fill_when_none_is_stored(&made_up_work_items)
        .await?
    {
        FillOfEmptyRepository::Filled => Ok(made_up_work_items.len()),
        FillOfEmptyRepository::WorkItemsAlreadyStored => Ok(0),
    }
}
