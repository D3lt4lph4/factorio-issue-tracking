use std::sync::Arc;

use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::served_floor::floor_snapshot::{FloorSnapshot, floor_snapshot};
use factory_domain::computed::served_floor::snapshot_period::SnapshotPeriod;
use factory_domain::computed::synced_floor::SyncedFloor;

use crate::configuration_in_force::{ConfigurationInForce, FaultyConfiguration};
use crate::ports::machine::clock::Clock;
use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::synced_work_item_repository::SyncedWorkItemRepository;

/// Why there is no floor to serve.
#[derive(Debug, thiserror::Error)]
pub enum ServedFloorError {
    #[error("{0}")]
    FaultyConfiguration(#[from] FaultyConfiguration),
    #[error("{0}")]
    Repository(#[from] RepositoryError),
}

/// The floor at this moment, computed from what is stored with the configuration in force.
pub async fn served_floor(
    configuration_in_force: &ConfigurationInForce,
    synced_work_items: &dyn SyncedWorkItemRepository,
    clock: &dyn Clock,
) -> Result<FloorSnapshot, ServedFloorError> {
    let floor_configuration: Arc<FloorPlan> =
        configuration_in_force.current_floor_configuration()?;
    let synced_floor: SyncedFloor = synced_work_items.synced_floor().await?;
    Ok(floor_snapshot(
        &floor_configuration,
        &synced_floor,
        &SnapshotPeriod {
            now: clock.now(),
            released_since: None,
        },
    ))
}
