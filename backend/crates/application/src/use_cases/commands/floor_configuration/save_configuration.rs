use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_domain::computed::checks_of_configuration::validate_floor_configuration::validate_floor_configuration;
use factory_domain::computed::floor_plan::FloorPlan;

use crate::ports::repositories::floor_configuration_repository::{
    FloorConfigurationRepository, SavedFloorConfiguration,
};
use crate::ports::repositories::repository_error::RepositoryError;

/// Why a configuration was not saved.
pub enum ConfigurationNotSaved {
    /// Every fault, at least one.
    Faulty(Vec<PlacedFault>),
    Repository(RepositoryError),
}

/// Saves the configuration when it passes every check, and returns its floor plan: it is in force for whatever starts from
/// then on. A sync run that is running keeps the one it started with.
pub async fn save_configuration(
    floor_configurations: &dyn FloorConfigurationRepository,
    floor_configuration: &FloorConfiguration,
) -> Result<FloorPlan, ConfigurationNotSaved> {
    let floor_plan: FloorPlan =
        validate_floor_configuration(floor_configuration).map_err(ConfigurationNotSaved::Faulty)?;
    let saved_floor_configuration: SavedFloorConfiguration = floor_configurations
        .save(floor_configuration)
        .await
        .map_err(ConfigurationNotSaved::Repository)?;
    tracing::info!(
        "saved the configuration {}, now in force: {} factories, {} lines",
        saved_floor_configuration.id,
        floor_plan.factories.len(),
        floor_plan.lines.len()
    );
    Ok(floor_plan)
}
