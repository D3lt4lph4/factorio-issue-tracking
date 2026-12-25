use factory_domain::storage::Storage;

use crate::error::ConfigError;
use crate::floor_configuration_file::StorageFile;

/// The prefix of the priority label when the configuration names none.
const DEFAULT_PRIORITY_PREFIX: &str = "priority::";

/// A storage needs a name, a capacity of at least 1 when one is given, and a non-empty priority prefix when one is given.
pub fn validate_storage(
    line_key: &str,
    storage_file: &StorageFile,
) -> Result<Storage, ConfigError> {
    if storage_file.name.trim().is_empty() {
        return Err(ConfigError::StorageWithoutName {
            line_key: line_key.to_string(),
        });
    }
    if storage_file.capacity == Some(0) {
        return Err(ConfigError::StorageCapacityZero {
            line_key: line_key.to_string(),
            storage_name: storage_file.name.clone(),
        });
    }
    if storage_file.priority_prefix.as_deref() == Some("") {
        return Err(ConfigError::StoragePriorityPrefixEmpty {
            line_key: line_key.to_string(),
            storage_name: storage_file.name.clone(),
        });
    }
    Ok(Storage {
        name: storage_file.name.clone(),
        label: storage_file.label.clone(),
        capacity: storage_file.capacity,
        priority_prefix: storage_file
            .priority_prefix
            .clone()
            .unwrap_or_else(|| DEFAULT_PRIORITY_PREFIX.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The storage `Backlog` of the line `development`, with nothing optional.
    fn storage_file() -> StorageFile {
        StorageFile {
            name: "Backlog".to_string(),
            label: "dev::backlog".to_string(),
            capacity: None,
            priority_prefix: None,
        }
    }

    #[test]
    fn a_storage_with_a_capacity_is_accepted_with_the_default_priority_prefix() {
        let storage_file = StorageFile {
            capacity: Some(150),
            ..storage_file()
        };
        assert_eq!(
            validate_storage("development", &storage_file).unwrap(),
            Storage {
                name: "Backlog".to_string(),
                label: "dev::backlog".to_string(),
                capacity: Some(150),
                priority_prefix: "priority::".to_string(),
            }
        );
    }

    #[test]
    fn a_storage_may_have_a_priority_prefix_but_no_capacity() {
        let storage_file = StorageFile {
            priority_prefix: Some("prio::".to_string()),
            ..storage_file()
        };
        let storage = validate_storage("development", &storage_file).unwrap();
        assert_eq!(storage.capacity, None);
        assert_eq!(storage.priority_prefix, "prio::");
    }

    #[test]
    fn an_empty_name_is_rejected() {
        let storage_file = StorageFile {
            name: "  ".to_string(),
            ..storage_file()
        };
        let config_error = validate_storage("development", &storage_file).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::StorageWithoutName { .. }
        ));
        assert!(config_error.to_string().contains("`development`"));
    }

    #[test]
    fn a_zero_capacity_is_rejected() {
        let storage_file = StorageFile {
            capacity: Some(0),
            ..storage_file()
        };
        let config_error = validate_storage("development", &storage_file).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::StorageCapacityZero { .. }
        ));
        assert!(
            config_error
                .to_string()
                .contains("`Backlog` of line `development`")
        );
    }

    #[test]
    fn an_empty_priority_prefix_is_rejected() {
        let storage_file = StorageFile {
            priority_prefix: Some(String::new()),
            ..storage_file()
        };
        let config_error = validate_storage("development", &storage_file).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::StoragePriorityPrefixEmpty { .. }
        ));
    }
}
