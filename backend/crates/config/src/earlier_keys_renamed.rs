//! Reads the configurations, stored or in `factory.yaml`, written while three keys did not say what they hold: `parked` on a
//! line, `places` on a step and `prefix` on the feature source.

use serde_yaml_ng::{Mapping, Value};

use crate::renamed_key::rename_key;

/// The document with `parked` as `parked_tanks`, `places` as `place_count` and `prefix` as `label_prefix`; everything
/// else, the order of the keys included, is as it was. `None` when there is nothing to rename: every document written
/// since then, a converted one too.
///
/// A line, a step or a feature source with both an earlier key and its current one is left as it is, for the checks to
/// refuse.
pub fn document_with_renamed_keys(document: &str) -> Option<String> {
    let written_configuration: Value = serde_json::from_str(document).ok()?;
    let converted_document: String =
        serde_json::to_string(&configuration_with_renamed_keys(&written_configuration)?)
            .expect("a value read from JSON can be written as JSON");
    Some(converted_document)
}

/// The same for the text of a `factory.yaml`; its comments are not kept.
pub fn yaml_with_renamed_keys(yaml_text: &str) -> Option<String> {
    let written_configuration: Value = serde_yaml_ng::from_str(yaml_text).ok()?;
    let converted_yaml_text: String =
        serde_yaml_ng::to_string(&configuration_with_renamed_keys(&written_configuration)?)
            .expect("a value read from YAML can be written as YAML");
    Some(converted_yaml_text)
}

/// `None` when there is nothing to rename.
fn configuration_with_renamed_keys(written_configuration: &Value) -> Option<Value> {
    let mut converted_configuration: Value = written_configuration.clone();
    rename_key_of_feature_source(&mut converted_configuration);
    rename_keys_of_lines(&mut converted_configuration);
    (converted_configuration != *written_configuration).then_some(converted_configuration)
}

fn rename_key_of_feature_source(written_configuration: &mut Value) {
    if let Some(written_feature_source) = written_configuration
        .get_mut("features")
        .and_then(Value::as_mapping_mut)
    {
        rename_key_unless_both_written(written_feature_source, "prefix", "label_prefix");
    }
}

fn rename_keys_of_lines(written_configuration: &mut Value) {
    let Some(written_lines): Option<&mut Mapping> = written_configuration
        .get_mut("lines")
        .and_then(Value::as_mapping_mut)
    else {
        return;
    };
    for written_line in written_lines.values_mut().filter_map(Value::as_mapping_mut) {
        rename_key_unless_both_written(written_line, "parked", "parked_tanks");
        rename_keys_of_steps(written_line);
    }
}

fn rename_keys_of_steps(written_line: &mut Mapping) {
    let Some(written_steps): Option<&mut Vec<Value>> = written_line
        .get_mut("steps")
        .and_then(Value::as_sequence_mut)
    else {
        return;
    };
    for written_step in written_steps.iter_mut().filter_map(Value::as_mapping_mut) {
        rename_key_unless_both_written(written_step, "places", "place_count");
    }
}

fn rename_key_unless_both_written(mapping: &mut Mapping, earlier_key: &str, current_key: &str) {
    if !mapping.contains_key(current_key) {
        rename_key(mapping, earlier_key, current_key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::placed_fault::PlacedFault;
    use crate::stored_document::written_in_document;
    use crate::written_floor_configuration::{
        WrittenFloorConfiguration, WrittenLine, WrittenParkedTank,
    };

    /// One line with a parked tank and one step of three places, and features told by a label prefix.
    const EARLIER_DOCUMENT: &str = r#"{"lines":{"dev":{"name":"Development","parked":[{"name":"On hold","label":"dev::on-hold"}],"steps":[{"name":"Doing","label":"dev::doing","places":3,"expected_days":0.5}],"ends_at":"released"}},"features":{"prefix":"feature::","source":"label_prefix"}}"#;

    fn converted_configuration() -> WrittenFloorConfiguration {
        written_in_document(&document_with_renamed_keys(EARLIER_DOCUMENT).unwrap()).unwrap()
    }

    #[test]
    fn the_parked_of_a_line_becomes_its_parked_tanks() {
        let written_line: &WrittenLine = &converted_configuration().lines["dev"];
        assert_eq!(
            written_line.parked_tanks,
            [WrittenParkedTank {
                name: "On hold".to_string(),
                label: "dev::on-hold".to_string(),
            }]
        );
    }

    #[test]
    fn the_places_of_a_step_become_its_place_count() {
        assert_eq!(
            converted_configuration().lines["dev"].steps[0].place_count,
            3
        );
    }

    #[test]
    fn the_prefix_of_the_feature_source_becomes_its_label_prefix() {
        assert_eq!(
            converted_configuration().features.label_prefix.as_deref(),
            Some("feature::")
        );
    }

    #[test]
    fn everything_else_is_left_as_it_was_in_the_same_order() {
        assert_eq!(
            document_with_renamed_keys(EARLIER_DOCUMENT).unwrap(),
            r#"{"lines":{"dev":{"name":"Development","parked_tanks":[{"name":"On hold","label":"dev::on-hold"}],"steps":[{"name":"Doing","label":"dev::doing","place_count":3,"expected_days":0.5}],"ends_at":"released"}},"features":{"label_prefix":"feature::","source":"label_prefix"}}"#
        );
    }

    #[test]
    fn a_priority_prefix_keeps_its_key() {
        let document: &str =
            r#"{"lines":{"dev":{"storage":{"priority_prefix":"urgency::"},"parked":[]}}}"#;
        assert_eq!(
            document_with_renamed_keys(document).unwrap(),
            r#"{"lines":{"dev":{"storage":{"priority_prefix":"urgency::"},"parked_tanks":[]}}}"#
        );
    }

    #[test]
    fn a_line_keyed_like_an_earlier_key_keeps_its_key() {
        let document: &str = r#"{"lines":{"parked":{"parked":[]}}}"#;
        assert_eq!(
            document_with_renamed_keys(document).unwrap(),
            r#"{"lines":{"parked":{"parked_tanks":[]}}}"#
        );
    }

    #[test]
    fn a_converted_document_is_not_converted_again() {
        let converted_document: String = document_with_renamed_keys(EARLIER_DOCUMENT).unwrap();
        assert_eq!(document_with_renamed_keys(&converted_document), None);
    }

    #[test]
    fn an_earlier_key_beside_its_current_one_is_not_renamed() {
        for document in [
            r#"{"lines":{"dev":{"parked":[],"parked_tanks":[]}}}"#,
            r#"{"lines":{"dev":{"steps":[{"places":1,"place_count":2}]}}}"#,
            r#"{"features":{"prefix":"a::","label_prefix":"b::"}}"#,
        ] {
            assert_eq!(document_with_renamed_keys(document), None, "{document}");
        }
    }

    #[test]
    fn a_step_with_both_places_and_a_place_count_is_refused_at_its_places() {
        let document: String =
            EARLIER_DOCUMENT.replace(r#""places":3"#, r#""places":3,"place_count":3"#);
        let converted_document: String = document_with_renamed_keys(&document).unwrap();
        let placed_fault: PlacedFault = written_in_document(&converted_document).unwrap_err();
        assert_eq!(
            placed_fault.configuration_place.to_string(),
            "lines.dev.steps[0].places"
        );
    }

    #[test]
    fn a_document_without_the_shape_of_a_configuration_is_not_converted() {
        for document in ["{}", "not JSON", r#"{ "lines": [], "features": "epic" }"#] {
            assert_eq!(document_with_renamed_keys(document), None);
        }
    }
}
