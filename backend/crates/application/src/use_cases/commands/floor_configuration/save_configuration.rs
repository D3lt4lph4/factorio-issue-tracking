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
    /// There is no configuration to replace: the first one is only imported at start-up.
    NoConfigurationInForce,
    Repository(RepositoryError),
}

/// Saves the configuration when it passes every check and there is one in force to replace: it is in force for whatever
/// starts from then on. A sync run that is running keeps the one it started with.
pub async fn save_configuration(
    floor_configurations: &dyn FloorConfigurationRepository,
    floor_configuration: &FloorConfiguration,
) -> Result<(), ConfigurationNotSaved> {
    let floor_plan: FloorPlan =
        validate_floor_configuration(floor_configuration).map_err(ConfigurationNotSaved::Faulty)?;
    // Once there is a configuration there always is one, so this look cannot be overtaken before the save.
    let newest_floor_configuration: Option<SavedFloorConfiguration> = floor_configurations
        .newest()
        .await
        .map_err(ConfigurationNotSaved::Repository)?;
    if newest_floor_configuration.is_none() {
        return Err(ConfigurationNotSaved::NoConfigurationInForce);
    }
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
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use factory_floor_configuration_document::json_document::floor_configuration_in_document;
    use futures::future::{BoxFuture, FutureExt};

    use crate::test_saved_configuration::{SOUND_DOCUMENT, configuration_saved_with};

    use super::*;

    /// Holds the newest document, if any, and counts the saves.
    struct FakeFloorConfigurations {
        newest_document: Option<&'static str>,
        save_count: Mutex<usize>,
    }

    impl FakeFloorConfigurations {
        fn holding(newest_document: Option<&'static str>) -> Self {
            Self {
                newest_document,
                save_count: Mutex::default(),
            }
        }
    }

    impl FloorConfigurationRepository for FakeFloorConfigurations {
        fn newest(
            &self,
        ) -> BoxFuture<'_, Result<Option<SavedFloorConfiguration>, RepositoryError>> {
            async { Ok(self.newest_document.map(configuration_saved_with)) }.boxed()
        }

        fn save<'a>(
            &'a self,
            _floor_configuration: &'a FloorConfiguration,
        ) -> BoxFuture<'a, Result<SavedFloorConfiguration, RepositoryError>> {
            async {
                *self.save_count.lock().unwrap() += 1;
                Ok(configuration_saved_with(SOUND_DOCUMENT))
            }
            .boxed()
        }
    }

    fn sound_floor_configuration() -> FloorConfiguration {
        floor_configuration_in_document(SOUND_DOCUMENT).unwrap()
    }

    #[tokio::test]
    async fn a_sound_configuration_replaces_the_one_in_force() {
        let floor_configurations: FakeFloorConfigurations =
            FakeFloorConfigurations::holding(Some(SOUND_DOCUMENT));
        let save_outcome: Result<(), ConfigurationNotSaved> =
            save_configuration(&floor_configurations, &sound_floor_configuration()).await;
        assert!(save_outcome.is_ok());
        assert_eq!(*floor_configurations.save_count.lock().unwrap(), 1);
    }

    #[tokio::test]
    async fn a_configuration_is_not_saved_when_none_is_in_force() {
        let floor_configurations: FakeFloorConfigurations = FakeFloorConfigurations::holding(None);
        let save_outcome: Result<(), ConfigurationNotSaved> =
            save_configuration(&floor_configurations, &sound_floor_configuration()).await;
        assert!(matches!(
            save_outcome,
            Err(ConfigurationNotSaved::NoConfigurationInForce)
        ));
        assert_eq!(*floor_configurations.save_count.lock().unwrap(), 0);
    }
}
