use std::sync::{Arc, PoisonError, RwLock, RwLockWriteGuard};

use chrono::{DateTime, Utc};
use factory_config::{
    PlacedFault, WrittenFloorConfiguration, validate_floor_configuration, written_in_document,
};
use factory_domain::floor_configuration::FloorConfiguration;
use factory_store::floor_configuration::SavedFloorConfiguration;

/// The newest saved configuration, which every request and every sync reads when it starts; replaced when a newer one
/// is saved, while the program runs.
#[derive(Clone)]
pub struct ConfigurationInForce(Arc<RwLock<Arc<CheckedConfiguration>>>);

/// A saved configuration with what the checks of this version of the program say of it.
pub struct CheckedConfiguration {
    pub saved_floor_configuration: SavedFloorConfiguration,
    /// `None` when the document does not have the shape of a configuration; the fault then says where.
    pub written_floor_configuration: Option<WrittenFloorConfiguration>,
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
            .map_err(|_| FaultyConfiguration {
                saved_at: checked_configuration.saved_floor_configuration.saved_at,
            })
    }

    /// Of two configurations saved at the same moment the newest stays, in whatever order they arrive here.
    pub fn replace_with(&self, checked_configuration: CheckedConfiguration) {
        let mut in_force: RwLockWriteGuard<Arc<CheckedConfiguration>> =
            self.0.write().unwrap_or_else(PoisonError::into_inner);
        if checked_configuration.saved_floor_configuration.id
            > in_force.saved_floor_configuration.id
        {
            *in_force = Arc::new(checked_configuration);
        }
    }
}

impl CheckedConfiguration {
    pub fn of(saved_floor_configuration: SavedFloorConfiguration) -> Self {
        match written_in_document(&saved_floor_configuration.document) {
            Ok(written_floor_configuration) => Self {
                floor_configuration: validate_floor_configuration(&written_floor_configuration)
                    .map(Arc::new),
                written_floor_configuration: Some(written_floor_configuration),
                saved_floor_configuration,
            },
            Err(unexpected_shape) => Self {
                floor_configuration: Err(vec![unexpected_shape]),
                written_floor_configuration: None,
                saved_floor_configuration,
            },
        }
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
    use super::*;

    const SOUND_DOCUMENT: &str = r#"{
        "features": { "source": "epic" },
        "factories": [{ "name": "Main", "zone": "A1" }],
        "lines": { "development": {
            "name": "Development", "factory": "Main", "ends_at": "released",
            "steps": [{ "name": "Doing", "label": "dev::doing", "places": 1, "expected_days": 1 }]
        } }
    }"#;

    fn checked(saved_id: i64, document: &str) -> CheckedConfiguration {
        CheckedConfiguration::of(SavedFloorConfiguration {
            id: saved_id,
            saved_at: Utc::now(),
            document: document.to_string(),
        })
    }

    #[test]
    fn who_holds_the_configuration_keeps_it_when_a_newer_one_is_saved() {
        let configuration_in_force: ConfigurationInForce =
            ConfigurationInForce::new(checked(1, SOUND_DOCUMENT));
        let held_configuration: Arc<CheckedConfiguration> = configuration_in_force.current();
        configuration_in_force.replace_with(checked(2, SOUND_DOCUMENT));
        assert_eq!(held_configuration.saved_floor_configuration.id, 1);
        assert_eq!(
            configuration_in_force
                .current()
                .saved_floor_configuration
                .id,
            2
        );
    }

    #[test]
    fn a_configuration_saved_earlier_does_not_replace_a_newer_one() {
        let configuration_in_force: ConfigurationInForce =
            ConfigurationInForce::new(checked(2, SOUND_DOCUMENT));
        configuration_in_force.replace_with(checked(1, SOUND_DOCUMENT));
        assert_eq!(
            configuration_in_force
                .current()
                .saved_floor_configuration
                .id,
            2
        );
    }

    #[test]
    fn a_faulty_configuration_gives_no_floor_configuration() {
        let faulty_document: String = SOUND_DOCUMENT.replace("\"epic\"", "\"tarot\"");
        let configuration_in_force: ConfigurationInForce =
            ConfigurationInForce::new(checked(1, &faulty_document));
        assert!(
            configuration_in_force
                .current_floor_configuration()
                .is_err()
        );
        assert_eq!(configuration_in_force.current().placed_faults().len(), 1);
    }

    #[test]
    fn a_document_without_the_shape_of_a_configuration_has_a_fault_saying_so() {
        let checked_configuration: CheckedConfiguration = checked(1, "{}");
        assert!(checked_configuration.written_floor_configuration.is_none());
        assert!(
            checked_configuration.placed_faults()[0]
                .configuration_fault
                .to_string()
                .contains("missing field `features`")
        );
    }
}
