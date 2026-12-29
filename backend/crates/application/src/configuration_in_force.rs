use chrono::{DateTime, Utc};
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_domain::computed::checks_of_configuration::validate_floor_configuration::validate_floor_configuration;
use factory_domain::computed::floor_plan::FloorPlan;

use crate::ports::repositories::floor_configuration_repository::{
    FloorConfigurationRepository, SavedFloorConfiguration,
};
use crate::ports::repositories::repository_error::RepositoryError;

/// The newest saved configuration, which has no fault, with the floor plan it gives.
#[derive(Debug)]
pub struct ConfigurationInForce {
    pub floor_configuration: FloorConfiguration,
    pub floor_plan: FloorPlan,
}

/// Why there is no configuration in force. While the program runs, only a database that cannot be reached or that someone
/// else changed gives one.
#[derive(Debug, thiserror::Error)]
pub enum ConfigurationInForceError {
    #[error("{0}")]
    Repository(#[from] RepositoryError),
    #[error("the database holds no configuration")]
    NoneStored,
    #[error("{0}")]
    Faulty(#[from] FaultyStoredConfiguration),
}

/// A stored configuration that is not one, or that fails the checks of this version of the program.
#[derive(Debug, thiserror::Error)]
#[error(
    "the stored configuration {saved_id}, saved on {} UTC, has faults:{}",
    saved_at.format("%Y-%m-%d %H:%M"),
    fault_lines(placed_faults)
)]
pub struct FaultyStoredConfiguration {
    pub saved_id: i64,
    pub saved_at: DateTime<Utc>,
    /// At least one.
    pub placed_faults: Vec<PlacedFault>,
}

fn fault_lines(placed_faults: &[PlacedFault]) -> String {
    placed_faults
        .iter()
        .map(|placed_fault: &PlacedFault| format!("\n- {placed_fault}"))
        .collect()
}

/// Loads the configuration in force and checks it. The program keeps no copy: who needs it asks each time, and who holds
/// it keeps it as it was, whatever is saved afterwards.
pub async fn configuration_in_force(
    floor_configurations: &dyn FloorConfigurationRepository,
) -> Result<ConfigurationInForce, ConfigurationInForceError> {
    let newest_floor_configuration: SavedFloorConfiguration = floor_configurations
        .newest()
        .await?
        .ok_or(ConfigurationInForceError::NoneStored)?;
    Ok(ConfigurationInForce::of(newest_floor_configuration)?)
}

impl ConfigurationInForce {
    /// From the newest saved configuration.
    pub fn of(
        saved_floor_configuration: SavedFloorConfiguration,
    ) -> Result<Self, FaultyStoredConfiguration> {
        let SavedFloorConfiguration {
            id: saved_id,
            saved_at,
            floor_configuration,
        }: SavedFloorConfiguration = saved_floor_configuration;
        let faulty_stored_configuration =
            |placed_faults: Vec<PlacedFault>| FaultyStoredConfiguration {
                saved_id,
                saved_at,
                placed_faults,
            };
        let floor_configuration: FloorConfiguration =
            floor_configuration.map_err(faulty_stored_configuration)?;
        let floor_plan: FloorPlan = validate_floor_configuration(&floor_configuration)
            .map_err(faulty_stored_configuration)?;
        Ok(Self {
            floor_configuration,
            floor_plan,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::test_saved_configuration::{
        SOUND_DOCUMENT, configuration_saved_with, document_with_a_step_without_a_place,
        document_with_an_unknown_feature_source,
    };

    use super::*;

    /// The message of the refusal of a configuration stored with this document.
    fn refusal_of(document: &str) -> String {
        ConfigurationInForce::of(configuration_saved_with(document))
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn a_stored_configuration_without_a_fault_gives_the_lines_of_its_floor_plan() {
        let configuration_in_force: ConfigurationInForce =
            ConfigurationInForce::of(configuration_saved_with(SOUND_DOCUMENT)).unwrap();
        assert_eq!(
            configuration_in_force.floor_plan.lines.len(),
            configuration_in_force.floor_configuration.lines.len()
        );
    }

    #[test]
    fn a_stored_configuration_that_fails_a_check_is_refused_with_the_place_of_the_fault() {
        let refusal: String = refusal_of(&document_with_a_step_without_a_place());
        assert!(
            refusal.contains("\n- lines.development.steps[0].place_count: step `Doing`"),
            "{refusal}"
        );
    }

    #[test]
    fn a_stored_configuration_with_an_unknown_word_is_refused_naming_it() {
        let refusal: String = refusal_of(&document_with_an_unknown_feature_source());
        assert!(refusal.contains("tarot"), "{refusal}");
    }

    #[test]
    fn a_stored_document_without_the_shape_of_a_configuration_is_refused_naming_the_missing_field()
    {
        let refusal: String = refusal_of("{}");
        assert!(refusal.contains("missing field `features`"), "{refusal}");
    }
}
