use std::sync::Arc;

use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::served_floor::floor_snapshot::{FloorSnapshot, floor_snapshot};
use factory_domain::computed::served_floor::snapshot_period::SnapshotPeriod;
use factory_domain::computed::synced_floor::{SyncedFloor, synced_floor};

use crate::configuration_in_force::{ConfigurationInForce, FaultyConfiguration};
use crate::ports::machine::clock::Clock;
use crate::ports::repositories::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use crate::ports::repositories::repository_error::RepositoryError;

/// Why there is no floor to serve.
#[derive(Debug, thiserror::Error)]
pub enum ServedFloorError {
    #[error("{0}")]
    FaultyConfiguration(#[from] FaultyConfiguration),
    #[error("{0}")]
    Repository(#[from] RepositoryError),
}

/// The floor at this moment, computed from what is stored with the configuration in force. The work items and the features
/// are loaded one after the other, and may be of different moments of a running sync: accepted for a display, by decision
/// (`Decisions` in `model/tla/README.md`).
pub async fn served_floor(
    configuration_in_force: &ConfigurationInForce,
    copy_of_gitlab_repositories: &CopyOfGitlabRepositories,
    clock: &dyn Clock,
) -> Result<FloorSnapshot, ServedFloorError> {
    let floor_plan: Arc<FloorPlan> = configuration_in_force.current_floor_plan()?;
    let synced_work_items: Vec<SyncedWorkItem> =
        copy_of_gitlab_repositories.synced_work_items.all().await?;
    let features: Vec<Feature> = copy_of_gitlab_repositories.features.all().await?;
    let synced_floor: SyncedFloor = synced_floor(synced_work_items, features);
    Ok(floor_snapshot(
        &floor_plan,
        &synced_floor,
        &SnapshotPeriod {
            now: clock.now(),
            released_since: None,
        },
    ))
}
