//! Reads the documents stored by earlier versions of the program.

use crate::categories_moved_to_main_labels::document_with_main_labels;
use crate::earlier_keys_renamed::document_with_renamed_keys;
use crate::flows_moved_to_factories::document_with_flows_on_factories;

/// The document written as this version writes it. `None` when there is nothing to convert.
pub fn document_converted_to_this_version(document: &str) -> Option<String> {
    // The flows come last: their conversion reads the keys of this version only.
    let conversions: [fn(&str) -> Option<String>; 3] = [
        document_with_main_labels,
        document_with_renamed_keys,
        document_with_flows_on_factories,
    ];
    let mut converted_document: Option<String> = None;
    for convert in conversions {
        let document_so_far: &str = converted_document.as_deref().unwrap_or(document);
        converted_document = convert(document_so_far).or(converted_document);
    }
    converted_document
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stored_document::written_in_document;
    use crate::written_floor_configuration::{WrittenFloorConfiguration, WrittenLine};

    /// One line shipping by train, that says its category, which way it flows, and the places of its step.
    const EARLIER_DOCUMENT: &str = r#"{
        "features": { "source": "epic" },
        "factories": [{ "name": "Main", "zone": "A1" }],
        "lines": {
            "mail": { "name": "Mail", "factory": "Main", "category": "cat::mail", "ships_by": "train", "flows": "up",
                "ends_at": "done", "steps": [{ "name": "Doing", "label": "mail::doing", "places": 1, "expected_days": 1 }] }
        }
    }"#;

    #[test]
    fn a_document_from_before_every_conversion_is_converted_for_all_of_them() {
        let converted_document: String =
            document_converted_to_this_version(EARLIER_DOCUMENT).unwrap();
        let written_floor_configuration: WrittenFloorConfiguration =
            written_in_document(&converted_document).unwrap();
        let written_line: &WrittenLine = &written_floor_configuration.lines["mail"];
        assert_eq!(written_line.main_label.as_deref(), Some("cat::mail"));
        assert_eq!(
            written_floor_configuration.written_factories[0]
                .flows
                .as_deref(),
            Some("up")
        );
        assert_eq!(written_line.steps[0].place_count, 1);
    }

    #[test]
    fn a_document_with_categories_only_is_converted() {
        let document: String =
            EARLIER_DOCUMENT.replace(r#""ships_by": "train", "flows": "up","#, "");
        assert!(
            document_converted_to_this_version(&document)
                .unwrap()
                .contains(r#""main_label":"cat::mail""#)
        );
    }

    #[test]
    fn a_document_with_earlier_keys_only_is_converted() {
        let document: String = EARLIER_DOCUMENT
            .replace(r#""ships_by": "train", "flows": "up","#, "")
            .replace("category", "main_label");
        assert!(
            document_converted_to_this_version(&document)
                .unwrap()
                .contains(r#""place_count":1"#)
        );
    }

    #[test]
    fn a_converted_document_is_not_converted_again() {
        let converted_document: String =
            document_converted_to_this_version(EARLIER_DOCUMENT).unwrap();
        assert_eq!(
            document_converted_to_this_version(&converted_document),
            None
        );
    }
}
