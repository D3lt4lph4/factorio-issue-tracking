//! Reads the documents stored by earlier versions of the program.

use crate::categories_moved_to_main_labels::document_with_main_labels;
use crate::flows_moved_to_factories::document_with_flows_on_factories;

/// The document written as this version writes it. `None` when there is nothing to convert.
pub fn document_converted_to_this_version(document: &str) -> Option<String> {
    // First: the other conversion reads the main labels, and no category.
    let document_with_main_labels: Option<String> = document_with_main_labels(document);
    document_with_flows_on_factories(document_with_main_labels.as_deref().unwrap_or(document))
        .or(document_with_main_labels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stored_document::written_in_document;
    use crate::written_floor_configuration::{WrittenFloorConfiguration, WrittenLine};

    /// One line shipping by train, that says both its category and which way it flows.
    const EARLIER_DOCUMENT: &str = r#"{
        "features": { "source": "epic" },
        "factories": [{ "name": "Main", "zone": "A1" }],
        "lines": {
            "mail": { "name": "Mail", "factory": "Main", "category": "cat::mail", "ships_by": "train", "flows": "up",
                "ends_at": "done", "steps": [{ "name": "Doing", "label": "mail::doing", "places": 1, "expected_days": 1 }] }
        }
    }"#;

    #[test]
    fn a_document_with_categories_and_with_flows_on_its_lines_is_converted_for_both() {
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
    fn a_converted_document_is_not_converted_again() {
        let converted_document: String =
            document_converted_to_this_version(EARLIER_DOCUMENT).unwrap();
        assert_eq!(
            document_converted_to_this_version(&converted_document),
            None
        );
    }
}
