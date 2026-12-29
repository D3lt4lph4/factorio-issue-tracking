use std::sync::Arc;

use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_domain::computed::floor_plan::FloorPlan;

use crate::configuration_in_force::CheckedConfiguration;
use crate::ports::repositories::repository_error::RepositoryError;
use crate::use_cases::commands::copy_of_gitlab::fill_with_sample_work_items::{
    PortsOfSampleWorkItems, fill_with_sample_work_items,
};

/// Built from the configuration the program starts with; one saved afterwards leaves the stored work items alone.
pub(super) async fn show_sample_work_items(
    ports_of_sample_work_items: PortsOfSampleWorkItems<'_>,
    checked_configuration: &CheckedConfiguration,
) -> Result<(), RepositoryError> {
    let Ok(floor_configuration): &Result<Arc<FloorPlan>, Vec<PlacedFault>> =
        &checked_configuration.floor_configuration
    else {
        tracing::warn!("no sample work item is made up: the stored configuration has faults");
        return Ok(());
    };
    let saved_work_item_count: usize =
        fill_with_sample_work_items(ports_of_sample_work_items, floor_configuration).await?;
    if saved_work_item_count > 0 {
        tracing::info!("saved {saved_work_item_count} sample work items");
    }
    Ok(())
}
