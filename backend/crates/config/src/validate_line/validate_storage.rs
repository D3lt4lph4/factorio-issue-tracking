use factory_domain::storage::Storage;

use crate::error::ConfigError;
use crate::factory_file::StorageFile;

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

    fn file(name: &str, capacity: Option<u32>, priority_prefix: Option<&str>) -> StorageFile {
        StorageFile {
            name: name.to_string(),
            label: "dev::backlog".to_string(),
            capacity,
            priority_prefix: priority_prefix.map(str::to_string),
        }
    }

    #[test]
    fn a_storage_with_a_capacity_is_accepted_with_the_default_priority_prefix() {
        let storage = validate_storage("development", &file("Backlog", Some(150), None)).unwrap();
        assert_eq!(
            storage,
            Storage {
                name: "Backlog".to_string(),
                label: "dev::backlog".to_string(),
                capacity: Some(150),
                priority_prefix: "priority::".to_string(),
            }
        );
    }

    #[test]
    fn capacity_and_priority_prefix_are_optional() {
        let storage =
            validate_storage("development", &file("Backlog", None, Some("prio::"))).unwrap();
        assert_eq!(storage.capacity, None);
        assert_eq!(storage.priority_prefix, "prio::");
    }

    #[test]
    fn an_empty_name_is_rejected() {
        let error = validate_storage("development", &file("  ", None, None)).unwrap_err();
        assert!(matches!(error, ConfigError::StorageWithoutName { .. }));
        assert!(error.to_string().contains("`development`"));
    }

    #[test]
    fn a_zero_capacity_is_rejected() {
        let error = validate_storage("development", &file("Backlog", Some(0), None)).unwrap_err();
        assert!(matches!(error, ConfigError::StorageCapacityZero { .. }));
        assert!(
            error
                .to_string()
                .contains("`Backlog` of line `development`")
        );
    }

    #[test]
    fn an_empty_priority_prefix_is_rejected() {
        let error = validate_storage("development", &file("Backlog", None, Some(""))).unwrap_err();
        assert!(matches!(
            error,
            ConfigError::StoragePriorityPrefixEmpty { .. }
        ));
    }
}
