use factory_domain::computed::floor_plan::FloorPlan;

use crate::ports::repositories::repository_error::RepositoryError;
use crate::use_cases::commands::copy_of_gitlab::fill_with_sample_work_items::{
    PortsOfSampleWorkItems, fill_with_sample_work_items,
};

/// Built from the configuration the program starts with; one saved afterwards leaves the stored work items alone.
pub(super) async fn show_sample_work_items(
    ports_of_sample_work_items: PortsOfSampleWorkItems<'_>,
    floor_plan: &FloorPlan,
) -> Result<(), RepositoryError> {
    let saved_work_item_count: usize =
        fill_with_sample_work_items(ports_of_sample_work_items, floor_plan).await?;
    if saved_work_item_count > 0 {
        tracing::info!("saved {saved_work_item_count} sample work items");
    }
    Ok(())
}
