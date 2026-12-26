//! Renames a key of a document written by an earlier version of the program.

use serde_yaml_ng::{Mapping, Value};

/// The current key takes the place of the earlier one among the keys, with its value; nothing changes when the earlier key
/// is not written.
pub fn rename_key(mapping: &mut Mapping, earlier_key: &str, current_key: &str) {
    *mapping = std::mem::take(mapping)
        .into_iter()
        .map(|(key, written_value): (Value, Value)| {
            let renamed_key: Value = if key.as_str() == Some(earlier_key) {
                current_key.into()
            } else {
                key
            };
            (renamed_key, written_value)
        })
        .collect();
}
