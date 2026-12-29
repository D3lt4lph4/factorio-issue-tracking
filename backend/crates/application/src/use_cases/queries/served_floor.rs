use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use factory_domain::computed::served_floor::floor_snapshot::{FloorSnapshot, floor_snapshot};
use factory_domain::computed::served_floor::snapshot_period::SnapshotPeriod;
use factory_domain::computed::synced_floor::{SyncedFloor, synced_floor};

use crate::configuration_in_force::{
    ConfigurationInForce, ConfigurationInForceError, configuration_in_force,
};
use crate::ports::machine::clock::Clock;
use crate::ports::repositories::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use crate::ports::repositories::floor_configuration_repository::FloorConfigurationRepository;
use crate::ports::repositories::repository_error::RepositoryError;

/// Why there is no floor to serve.
#[derive(Debug, thiserror::Error)]
pub enum ServedFloorError {
    #[error("{0}")]
    ConfigurationInForce(#[from] ConfigurationInForceError),
    #[error("{0}")]
    Repository(#[from] RepositoryError),
}

/// The floor at this moment, computed from what is stored. The configuration in force, the work items and the features
/// are loaded one after the other, and may be of different moments of a running sync: accepted for a display, by decision
/// (`Decisions` in `model/tla/README.md`).
pub async fn served_floor(
    floor_configurations: &dyn FloorConfigurationRepository,
    copy_of_gitlab_repositories: &CopyOfGitlabRepositories,
    clock: &dyn Clock,
) -> Result<FloorSnapshot, ServedFloorError> {
    let ConfigurationInForce { floor_plan, .. }: ConfigurationInForce =
        configuration_in_force(floor_configurations).await?;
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
