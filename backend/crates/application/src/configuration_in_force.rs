use std::sync::{Arc, PoisonError, RwLock, RwLockWriteGuard};

use chrono::{DateTime, Utc};
use factory_domain::aggregates::floor_configuration::written_floor_configuration::WrittenFloorConfiguration;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_domain::computed::checks_of_configuration::validate_floor_configuration::validate_floor_configuration;
use factory_domain::computed::floor_plan::FloorConfiguration;

use crate::ports::floor_configuration_repository::SavedFloorConfiguration;

/// The newest saved configuration, which every request and every sync reads when it starts; replaced when a newer one
/// is saved, while the program runs.
#[derive(Clone)]
pub struct ConfigurationInForce(Arc<RwLock<Arc<CheckedConfiguration>>>);

/// A saved configuration with what the checks of this version of the program say of it.
pub struct CheckedConfiguration {
    pub saved_floor_configuration: SavedFloorConfiguration,
    /// What is drawn and synced, or the faults that prevent it: the checks may have changed since it was saved.
    pub floor_configuration: Result<Arc<FloorConfiguration>, Vec<PlacedFault>>,
}

/// The configuration in force has faults, so there is no floor.
#[derive(Debug, thiserror::Error)]
#[error(
    "The configuration saved on {} UTC no longer passes the checks: there is no floor until a repaired one is saved.",
    saved_at.format("%Y-%m-%d %H:%M")
)]
pub struct FaultyConfiguration {
    saved_at: DateTime<Utc>,
}

impl ConfigurationInForce {
    pub fn new(checked_configuration: CheckedConfiguration) -> Self {
        Self(Arc::new(RwLock::new(Arc::new(checked_configuration))))
    }

    /// The configuration in force now; who holds it keeps it, whatever is saved afterwards.
    pub fn current(&self) -> Arc<CheckedConfiguration> {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn current_floor_configuration(
        &self,
    ) -> Result<Arc<FloorConfiguration>, FaultyConfiguration> {
        let checked_configuration: Arc<CheckedConfiguration> = self.current();
        checked_configuration
            .floor_configuration
            .clone()
            .map_err(|_: Vec<PlacedFault>| FaultyConfiguration {
                saved_at: checked_configuration.saved_floor_configuration.saved_at,
            })
    }

    /// Of two configurations saved at the same moment the newest stays, in whatever order they arrive here.
    pub fn replace_with(&self, checked_configuration: CheckedConfiguration) {
        let mut configuration_in_force: RwLockWriteGuard<Arc<CheckedConfiguration>> =
            self.0.write().unwrap_or_else(PoisonError::into_inner);
        if checked_configuration.saved_floor_configuration.id
            > configuration_in_force.saved_floor_configuration.id
        {
            *configuration_in_force = Arc::new(checked_configuration);
        }
    }
}

impl CheckedConfiguration {
    pub fn of(saved_floor_configuration: SavedFloorConfiguration) -> Self {
        let floor_configuration: Result<FloorConfiguration, Vec<PlacedFault>> =
            match &saved_floor_configuration.written_floor_configuration {
                Ok(written_floor_configuration) => {
                    validate_floor_configuration(written_floor_configuration)
                }
                Err(unexpected_shape) => Err(vec![unexpected_shape.clone()]),
            };
        Self {
            floor_configuration: floor_configuration.map(Arc::new),
            saved_floor_configuration,
        }
    }

    /// `None` when the document does not have the shape of a configuration; the fault then says where.
    pub fn written_floor_configuration(&self) -> Option<&WrittenFloorConfiguration> {
        self.saved_floor_configuration
            .written_floor_configuration
            .as_ref()
            .ok()
    }

    /// Empty when the configuration passes the checks.
    pub fn placed_faults(&self) -> &[PlacedFault] {
        match &self.floor_configuration {
            Ok(_) => &[],
            Err(placed_faults) => placed_faults,
        }
    }
}

#[cfg(test)]
mod tests {
    use factory_floor_configuration_document::json_document::written_in_document;

    use super::*;

    const SOUND_DOCUMENT: &str = r#"{
        "features": { "source": "epic" },
        "factories": [{ "name": "Main", "zone": "A1" }],
        "lines": { "development": {
            "name": "Development", "factory": "Main", "main_label": "cat::dev", "ends_at": "released",
            "steps": [{ "name": "Doing", "label": "dev::doing", "place_count": 1, "expected_days": 1 }]
        } }
    }"#;

    const EARLIER_SAVED_ID: i64 = 1;
    const NEWER_SAVED_ID: i64 = 2;

    fn checked(saved_id: i64, document: &str) -> CheckedConfiguration {
        CheckedConfiguration::of(SavedFloorConfiguration {
            id: saved_id,
            saved_at: Utc::now(),
            document: document.to_string(),
            written_floor_configuration: written_in_document(document),
        })
    }

    fn saved_as(saved_id: i64) -> CheckedConfiguration {
        checked(saved_id, SOUND_DOCUMENT)
    }

    /// The number under which the configuration in force was saved.
    fn saved_id_in_force(configuration_in_force: &ConfigurationInForce) -> i64 {
        configuration_in_force
            .current()
            .saved_floor_configuration
            .id
    }

    #[test]
    fn who_holds_the_configuration_keeps_it_when_a_newer_one_is_saved() {
        let configuration_in_force: ConfigurationInForce =
            ConfigurationInForce::new(saved_as(EARLIER_SAVED_ID));
        let held_configuration: Arc<CheckedConfiguration> = configuration_in_force.current();
        configuration_in_force.replace_with(saved_as(NEWER_SAVED_ID));
        assert_eq!(
            held_configuration.saved_floor_configuration.id,
            EARLIER_SAVED_ID
        );
    }

    #[test]
    fn a_newer_saved_configuration_replaces_the_one_in_force() {
        let configuration_in_force: ConfigurationInForce =
            ConfigurationInForce::new(saved_as(EARLIER_SAVED_ID));
        configuration_in_force.replace_with(saved_as(NEWER_SAVED_ID));
        assert_eq!(saved_id_in_force(&configuration_in_force), NEWER_SAVED_ID);
    }

    #[test]
    fn a_configuration_saved_earlier_does_not_replace_a_newer_one() {
        let configuration_in_force: ConfigurationInForce =
            ConfigurationInForce::new(saved_as(NEWER_SAVED_ID));
        configuration_in_force.replace_with(saved_as(EARLIER_SAVED_ID));
        assert_eq!(saved_id_in_force(&configuration_in_force), NEWER_SAVED_ID);
    }

    /// A configuration whose source of features is one the checks do not know.
    fn configuration_with_an_unknown_feature_source() -> CheckedConfiguration {
        let faulty_document: String = SOUND_DOCUMENT.replace("\"epic\"", "\"tarot\"");
        checked(EARLIER_SAVED_ID, &faulty_document)
    }

    #[test]
    fn a_faulty_configuration_gives_no_floor_configuration() {
        let configuration_in_force: ConfigurationInForce =
            ConfigurationInForce::new(configuration_with_an_unknown_feature_source());
        assert!(
            configuration_in_force
                .current_floor_configuration()
                .is_err()
        );
    }

    #[test]
    fn a_faulty_configuration_keeps_each_of_its_faults() {
        let checked_configuration: CheckedConfiguration =
            configuration_with_an_unknown_feature_source();
        assert_eq!(checked_configuration.placed_faults().len(), 1);
    }

    #[test]
    fn a_document_without_the_shape_of_a_configuration_is_not_read_as_written() {
        let checked_configuration: CheckedConfiguration = checked(EARLIER_SAVED_ID, "{}");
        assert!(
            checked_configuration
                .written_floor_configuration()
                .is_none()
        );
    }

    #[test]
    fn a_document_without_the_shape_of_a_configuration_has_a_fault_naming_the_missing_field() {
        let checked_configuration: CheckedConfiguration = checked(EARLIER_SAVED_ID, "{}");
        assert!(
            checked_configuration.placed_faults()[0]
                .configuration_fault
                .to_string()
                .contains("missing field `features`")
        );
    }
}
