use factory_domain::label::Label;
use factory_domain::storage::Storage;

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::placed_fault::PlacedFault;
use crate::validated::{Validated, sound_unless};
use crate::written_floor_configuration::WrittenStorage;

/// The prefix of the priority label when the configuration names none.
const DEFAULT_PRIORITY_PREFIX: &str = "priority::";

/// A storage needs a name, a label, a capacity of at least 1 when one is given, and a non-empty priority prefix when one is given.
pub fn validate_storage(line_key: &str, written_storage: &WrittenStorage) -> Validated<Storage> {
    let storage_place: ConfigurationPlace = ConfigurationPlace::line(line_key).key("storage");
    let mut placed_faults: Vec<PlacedFault> = vec![];
    if written_storage.name.trim().is_empty() {
        placed_faults.push(
            ConfigurationFault::StorageWithoutName {
                line_key: line_key.to_string(),
            }
            .at(storage_place.clone().key("name")),
        );
    }
    let label: Label = Label::from(written_storage.label.as_str());
    if label.is_blank() {
        placed_faults.push(
            ConfigurationFault::StorageWithoutLabel {
                line_key: line_key.to_string(),
            }
            .at(storage_place.clone().key("label")),
        );
    }
    if written_storage.capacity == Some(0) {
        placed_faults.push(
            ConfigurationFault::StorageCapacityZero {
                line_key: line_key.to_string(),
                storage_name: written_storage.name.clone(),
            }
            .at(storage_place.clone().key("capacity")),
        );
    }
    if written_storage.priority_prefix.as_deref() == Some("") {
        placed_faults.push(
            ConfigurationFault::StoragePriorityPrefixEmpty {
                line_key: line_key.to_string(),
                storage_name: written_storage.name.clone(),
            }
            .at(storage_place.key("priority_prefix")),
        );
    }
    sound_unless(placed_faults)?;
    Ok(Storage {
        name: written_storage.name.clone(),
        label,
        capacity: written_storage.capacity,
        priority_prefix: written_storage
            .priority_prefix
            .clone()
            .unwrap_or_else(|| DEFAULT_PRIORITY_PREFIX.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_refused_configuration::RefusedConfiguration;

    /// The storage `Backlog` of the line `development`, with nothing optional.
    fn written_storage() -> WrittenStorage {
        WrittenStorage {
            name: "Backlog".to_string(),
            label: "dev::backlog".to_string(),
            capacity: None,
            priority_prefix: None,
        }
    }

    #[test]
    fn a_storage_with_a_capacity_is_accepted_with_the_default_priority_prefix() {
        let written_storage: WrittenStorage = WrittenStorage {
            capacity: Some(150),
            ..written_storage()
        };
        assert_eq!(
            validate_storage("development", &written_storage).unwrap(),
            Storage {
                name: "Backlog".to_string(),
                label: Label::from("dev::backlog"),
                capacity: Some(150),
                priority_prefix: "priority::".to_string(),
            }
        );
    }

    #[test]
    fn a_storage_may_have_a_priority_prefix_but_no_capacity() {
        let written_storage: WrittenStorage = WrittenStorage {
            priority_prefix: Some("prio::".to_string()),
            ..written_storage()
        };
        let storage: Storage = validate_storage("development", &written_storage).unwrap();
        assert_eq!(storage.capacity, None);
        assert_eq!(storage.priority_prefix, "prio::");
    }

    #[test]
    fn an_empty_name_is_rejected() {
        let written_storage: WrittenStorage = WrittenStorage {
            name: "  ".to_string(),
            ..written_storage()
        };
        let configuration_fault: ConfigurationFault =
            validate_storage("development", &written_storage).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::StorageWithoutName { .. }
        ));
        assert!(configuration_fault.to_string().contains("`development`"));
    }

    #[test]
    fn a_blank_label_is_refused_at_the_label() {
        for blank_label in ["", "  "] {
            let written_storage: WrittenStorage = WrittenStorage {
                label: blank_label.to_string(),
                ..written_storage()
            };
            let placed_fault: PlacedFault =
                validate_storage("development", &written_storage).only_placed_fault();
            assert_eq!(
                placed_fault.to_string(),
                "lines.development.storage.label: the storage of line `development` has no label; write the GitLab label that puts a work item in it"
            );
        }
    }

    #[test]
    fn a_zero_capacity_is_rejected() {
        let written_storage: WrittenStorage = WrittenStorage {
            capacity: Some(0),
            ..written_storage()
        };
        let configuration_fault: ConfigurationFault =
            validate_storage("development", &written_storage).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::StorageCapacityZero { .. }
        ));
        assert!(
            configuration_fault
                .to_string()
                .contains("`Backlog` of line `development`")
        );
    }

    #[test]
    fn an_empty_priority_prefix_is_rejected() {
        let written_storage: WrittenStorage = WrittenStorage {
            priority_prefix: Some(String::new()),
            ..written_storage()
        };
        let configuration_fault: ConfigurationFault =
            validate_storage("development", &written_storage).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::StoragePriorityPrefixEmpty { .. }
        ));
    }
}
