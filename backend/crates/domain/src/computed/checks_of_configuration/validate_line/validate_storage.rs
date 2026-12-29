use crate::computed::floor_plan::storage_plan::StoragePlan;
use crate::label::Label;

use crate::aggregates::floor_configuration::storage::Storage;
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::{Validated, sound_unless};

/// The prefix of the priority label when the configuration names none.
const DEFAULT_PRIORITY_PREFIX: &str = "priority::";

/// A storage needs a name, a label, a capacity of at least 1 when one is given, and a non-empty priority prefix when one is given.
pub fn validate_storage(line_key: &str, storage: &Storage) -> Validated<StoragePlan> {
    sound_unless(
        [
            storage_without_name(line_key, storage),
            storage_without_label(line_key, &storage.label),
            storage_capacity_of_zero(line_key, storage),
            empty_priority_prefix(line_key, storage),
        ]
        .concat(),
    )?;
    Ok(StoragePlan {
        name: storage.name.clone(),
        label: storage.label.clone(),
        capacity: storage.capacity,
        priority_prefix: storage
            .priority_prefix
            .clone()
            .unwrap_or_else(|| DEFAULT_PRIORITY_PREFIX.to_string()),
    })
}

fn storage_without_name(line_key: &str, storage: &Storage) -> Vec<PlacedFault> {
    if !storage.name.trim().is_empty() {
        return vec![];
    }
    vec![
        ConfigurationFault::StorageWithoutName {
            line_key: line_key.to_string(),
        }
        .at(storage_place(line_key).key("name")),
    ]
}

fn storage_without_label(line_key: &str, label: &Label) -> Vec<PlacedFault> {
    if !label.is_blank() {
        return vec![];
    }
    vec![
        ConfigurationFault::StorageWithoutLabel {
            line_key: line_key.to_string(),
        }
        .at(storage_place(line_key).key("label")),
    ]
}

fn storage_capacity_of_zero(line_key: &str, storage: &Storage) -> Vec<PlacedFault> {
    if storage.capacity != Some(0) {
        return vec![];
    }
    vec![
        ConfigurationFault::StorageCapacityZero {
            line_key: line_key.to_string(),
            storage_name: storage.name.clone(),
        }
        .at(storage_place(line_key).key("capacity")),
    ]
}

fn empty_priority_prefix(line_key: &str, storage: &Storage) -> Vec<PlacedFault> {
    if storage.priority_prefix.as_deref() != Some("") {
        return vec![];
    }
    vec![
        ConfigurationFault::StoragePriorityPrefixEmpty {
            line_key: line_key.to_string(),
            storage_name: storage.name.clone(),
        }
        .at(storage_place(line_key).key("priority_prefix")),
    ]
}

fn storage_place(line_key: &str) -> ConfigurationPlace {
    ConfigurationPlace::line(line_key).key("storage")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;

    /// The storage `Backlog` of the line `development`, with nothing optional.
    fn backlog() -> Storage {
        Storage {
            name: "Backlog".to_string(),
            label: Label::from("dev::backlog"),
            capacity: None,
            priority_prefix: None,
        }
    }

    #[test]
    fn a_storage_keeps_its_name_and_its_label() {
        let storage_plan: StoragePlan = validate_storage("development", &backlog()).unwrap();
        assert_eq!(storage_plan.name, "Backlog");
        assert_eq!(storage_plan.label, Label::from("dev::backlog"));
    }

    #[test]
    fn a_storage_keeps_the_capacity_it_writes() {
        const CAPACITY: u32 = 150;
        let storage: Storage = Storage {
            capacity: Some(CAPACITY),
            ..backlog()
        };
        let storage_plan: StoragePlan = validate_storage("development", &storage).unwrap();
        assert_eq!(storage_plan.capacity, Some(CAPACITY));
    }

    #[test]
    fn a_storage_writing_no_capacity_has_none() {
        let storage_plan: StoragePlan = validate_storage("development", &backlog()).unwrap();
        assert_eq!(storage_plan.capacity, None);
    }

    #[test]
    fn a_storage_keeps_the_priority_prefix_it_writes() {
        let storage: Storage = Storage {
            priority_prefix: Some("prio::".to_string()),
            ..backlog()
        };
        let storage_plan: StoragePlan = validate_storage("development", &storage).unwrap();
        assert_eq!(storage_plan.priority_prefix, "prio::");
    }

    #[test]
    fn a_storage_writing_no_priority_prefix_has_the_default_one() {
        let storage_plan: StoragePlan = validate_storage("development", &backlog()).unwrap();
        assert_eq!(storage_plan.priority_prefix, "priority::");
    }

    #[test]
    fn a_blank_name_is_rejected_naming_the_line_of_the_storage() {
        let storage: Storage = Storage {
            name: "  ".to_string(),
            ..backlog()
        };
        let configuration_fault: ConfigurationFault =
            validate_storage("development", &storage).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::StorageWithoutName { .. }
        ));
        assert!(configuration_fault.to_string().contains("`development`"));
    }

    #[test]
    fn a_blank_label_is_refused_at_the_label() {
        for blank_label in ["", "  "] {
            let storage: Storage = Storage {
                label: Label::from(blank_label),
                ..backlog()
            };
            let placed_fault: PlacedFault =
                validate_storage("development", &storage).only_placed_fault();
            assert_eq!(
                placed_fault.to_string(),
                "lines.development.storage.label: the storage of line `development` has no label; write the GitLab label that puts a work item in it"
            );
        }
    }

    #[test]
    fn a_zero_capacity_is_rejected() {
        let storage: Storage = Storage {
            capacity: Some(0),
            ..backlog()
        };
        let configuration_fault: ConfigurationFault =
            validate_storage("development", &storage).only_fault();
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
        let storage: Storage = Storage {
            priority_prefix: Some(String::new()),
            ..backlog()
        };
        let configuration_fault: ConfigurationFault =
            validate_storage("development", &storage).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::StoragePriorityPrefixEmpty { .. }
        ));
    }
}
