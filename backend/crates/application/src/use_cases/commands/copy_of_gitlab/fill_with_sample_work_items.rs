use chrono::{DateTime, Utc};
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_domain::computed::floor_plan::FloorPlan;

use crate::ports::machine::clock::Clock;
use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::synced_work_item_repository::SyncedWorkItemRepository;
use crate::ports::sample_work_items::SampleWorkItems;

/// Where the made-up work items come from, where they are saved, and the moment they are made up for.
pub struct PortsOfSampleWorkItems<'a> {
    pub sample_work_items: &'a dyn SampleWorkItems,
    pub synced_work_items: &'a dyn SyncedWorkItemRepository,
    pub clock: &'a dyn Clock,
}

/// Fills an empty database with the made-up floor of this configuration; does nothing when it holds a work item.
/// Returns how many work items it saved.
pub async fn fill_with_sample_work_items(
    ports_of_sample_work_items: PortsOfSampleWorkItems<'_>,
    floor_configuration: &FloorPlan,
) -> Result<usize, RepositoryError> {
    let PortsOfSampleWorkItems {
        sample_work_items,
        synced_work_items,
        clock,
    }: PortsOfSampleWorkItems<'_> = ports_of_sample_work_items;
    let now: DateTime<Utc> = clock.now();
    if !synced_work_items.is_empty().await? {
        return Ok(0);
    }
    let made_up_work_items: Vec<SyncedWorkItem> =
        sample_work_items.made_up_for(floor_configuration, now);
    for made_up_work_item in &made_up_work_items {
        synced_work_items.save(made_up_work_item).await?;
    }
    Ok(made_up_work_items.len())
}
