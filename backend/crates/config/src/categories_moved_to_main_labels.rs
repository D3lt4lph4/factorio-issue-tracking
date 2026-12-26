//! Reads the documents stored while a line had a `category`, which it could leave out, and could be only for the work items
//! carrying the category of no other line.

use serde_yaml_ng::{Mapping, Value};

const CATEGORY_KEY: &str = "category";
const MAIN_LABEL_KEY: &str = "main_label";
const ONLY_KEY: &str = "only";
const NO_OTHER_CATEGORY_KEY: &str = "no_other_category";

/// The document with the category of each line as its main label, and the lines only for the work items of no other
/// category last in the priority between main labels; everything else, the order of the lines included, is as it was.
/// `None` when there is nothing to move: every document written since then, a converted one too.
///
/// A line that had no category is left without a main label, for the checks to refuse.
pub fn document_with_main_labels(document: &str) -> Option<String> {
    // A value of the YAML library keeps the order of the keys.
    let mut ordered_document: Value = serde_json::from_str(document).ok()?;
    let written_lines: &mut Mapping = ordered_document.get_mut("lines")?.as_mapping_mut()?;
    if !written_lines.values().any(tells_categories) {
        return None;
    }
    let main_label_priority: Vec<Value> = main_label_priority(written_lines);
    for written_line in written_lines.values_mut().filter_map(Value::as_mapping_mut) {
        move_category_to_main_label(written_line);
        remove_no_other_category(written_line);
    }
    if !main_label_priority.is_empty() {
        ordered_document
            .as_mapping_mut()?
            .insert("main_label_priority".into(), main_label_priority.into());
    }
    let converted_document: String = serde_json::to_string(&ordered_document)
        .expect("a value read from JSON can be written as JSON");
    Some(converted_document)
}

fn tells_categories(written_line: &Value) -> bool {
    written_line.get(CATEGORY_KEY).is_some() || no_other_category(written_line).is_some()
}

/// What the `only` of the line says of the other categories; `None` when it says nothing.
fn no_other_category(written_line: &Value) -> Option<&Value> {
    written_line.get(ONLY_KEY)?.get(NO_OTHER_CATEGORY_KEY)
}

fn is_only_for_no_other_category(written_line: &Value) -> bool {
    no_other_category(written_line).and_then(Value::as_bool) == Some(true)
}

/// The categories of the other lines, then those of the lines only for the work items of no other category; empty when
/// there is no such line.
fn main_label_priority(written_lines: &Mapping) -> Vec<Value> {
    let (last_lines, first_lines): (Vec<&Value>, Vec<&Value>) = written_lines
        .values()
        .partition(|written_line: &&Value| is_only_for_no_other_category(written_line));
    if last_lines.is_empty() {
        return vec![];
    }
    let mut main_label_priority: Vec<Value> = vec![];
    for category in first_lines
        .into_iter()
        .chain(last_lines)
        .filter_map(|written_line: &Value| written_line.get(CATEGORY_KEY))
    {
        if !main_label_priority.contains(category) {
            main_label_priority.push(category.clone());
        }
    }
    main_label_priority
}

/// The main label takes the place of the category among the keys of the line.
fn move_category_to_main_label(written_line: &mut Mapping) {
    *written_line = std::mem::take(written_line)
        .into_iter()
        .map(|(key, written_value): (Value, Value)| {
            let current_key: Value = if key.as_str() == Some(CATEGORY_KEY) {
                MAIN_LABEL_KEY.into()
            } else {
                key
            };
            (current_key, written_value)
        })
        .collect();
}

/// Removes the whole `only` when it restricts nothing else.
fn remove_no_other_category(written_line: &mut Mapping) {
    let Some(written_line_only): Option<&mut Mapping> = written_line
        .get_mut(ONLY_KEY)
        .and_then(Value::as_mapping_mut)
    else {
        return;
    };
    let was_written: bool = written_line_only
        .shift_remove(NO_OTHER_CATEGORY_KEY)
        .is_some();
    if was_written && written_line_only.is_empty() {
        written_line.shift_remove(ONLY_KEY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stored_document::written_in_document;
    use crate::test_refused_configuration::RefusedConfiguration;
    use crate::validate_floor_configuration::validate_floor_configuration;
    use crate::written_floor_configuration::{WrittenFloorConfiguration, WrittenLineOnly};

    /// The document of an earlier version holding these lines, each as `"key": { ... }` without its name, its factory, its
    /// step and its end.
    fn earlier_document(lines: &[(&str, &str)]) -> String {
        let written_lines: Vec<String> = lines
            .iter()
            .map(|(line_key, own_keys): &(&str, &str)| {
                format!(
                    r#""{line_key}": {{ "name": "{line_key}", "factory": "Main", {own_keys} "ends_at": "done",
                    "steps": [{{ "name": "Doing", "label": "{line_key}::doing", "places": 1, "expected_days": 0.5 }}] }}"#
                )
            })
            .collect();
        format!(
            r#"{{ "features": {{ "source": "epic" }}, "factories": [{{ "name": "Main", "zone": "A1" }}],
            "clients": {{ "haropa": {{ "name": "Haropa", "label": "Haropa" }} }}, "lines": {{ {} }} }}"#,
            written_lines.join(", ")
        )
    }

    fn converted_configuration(document: &str) -> WrittenFloorConfiguration {
        written_in_document(&document_with_main_labels(document).unwrap()).unwrap()
    }

    /// `bugs` takes the bugs of no other category; `dev` and `support` take everything of theirs.
    fn document_with_a_line_for_no_other_category() -> String {
        earlier_document(&[
            (
                "bugs",
                r#""category": "kind::bug", "only": { "no_other_category": true },"#,
            ),
            ("dev", r#""category": "cat::dev","#),
            ("support", r#""category": "cat::support","#),
        ])
    }

    #[test]
    fn the_category_of_a_line_becomes_its_main_label() {
        let written_floor_configuration: WrittenFloorConfiguration =
            converted_configuration(&earlier_document(&[("dev", r#""category": "cat::dev","#)]));
        assert_eq!(
            written_floor_configuration.lines["dev"]
                .main_label
                .as_deref(),
            Some("cat::dev")
        );
    }

    #[test]
    fn the_lines_for_no_other_category_come_last_in_the_priority() {
        assert_eq!(
            converted_configuration(&document_with_a_line_for_no_other_category())
                .main_label_priority,
            ["cat::dev", "cat::support", "kind::bug"]
        );
    }

    #[test]
    fn several_lines_for_no_other_category_keep_their_order_in_the_priority() {
        let document: String = earlier_document(&[
            (
                "bugs",
                r#""category": "kind::bug", "only": { "no_other_category": true },"#,
            ),
            ("dev", r#""category": "cat::dev","#),
            (
                "ideas",
                r#""category": "kind::idea", "only": { "no_other_category": true },"#,
            ),
        ]);
        assert_eq!(
            converted_configuration(&document).main_label_priority,
            ["cat::dev", "kind::bug", "kind::idea"]
        );
    }

    #[test]
    fn a_category_shared_by_two_lines_is_once_in_the_priority() {
        let document: String = earlier_document(&[
            (
                "haropa",
                r#""category": "cat::support", "only": { "client": "haropa", "no_other_category": false },"#,
            ),
            ("support", r#""category": "cat::support","#),
            (
                "bugs",
                r#""category": "kind::bug", "only": { "no_other_category": true },"#,
            ),
        ]);
        assert_eq!(
            converted_configuration(&document).main_label_priority,
            ["cat::support", "kind::bug"]
        );
    }

    #[test]
    fn a_document_without_a_line_for_no_other_category_is_given_no_priority() {
        let document: String = earlier_document(&[
            ("dev", r#""category": "cat::dev","#),
            ("support", r#""category": "cat::support","#),
        ]);
        assert!(
            converted_configuration(&document)
                .main_label_priority
                .is_empty()
        );
    }

    #[test]
    fn an_only_left_empty_is_removed() {
        assert_eq!(
            converted_configuration(&document_with_a_line_for_no_other_category()).lines["bugs"]
                .only,
            None
        );
    }

    #[test]
    fn an_only_keeps_its_other_restrictions() {
        let document: String = earlier_document(&[(
            "bugs",
            r#""category": "kind::bug", "only": { "client": "haropa", "no_other_category": true },"#,
        )]);
        assert_eq!(
            converted_configuration(&document).lines["bugs"].only,
            Some(WrittenLineOnly {
                client: Some("haropa".to_string()),
                by_email: None,
            })
        );
    }

    #[test]
    fn a_line_without_a_category_is_refused_for_its_missing_main_label() {
        let document: String =
            earlier_document(&[("dev", r#""category": "cat::dev","#), ("ops", "")]);
        assert_eq!(
            validate_floor_configuration(&converted_configuration(&document))
                .only_placed_fault()
                .configuration_place
                .to_string(),
            "lines.ops.main_label"
        );
    }

    #[test]
    fn a_restricted_line_before_an_unrestricted_one_of_its_category_passes_the_checks() {
        let document: String = earlier_document(&[
            (
                "haropa",
                r#""category": "cat::support", "only": { "client": "haropa", "no_other_category": false },"#,
            ),
            ("support", r#""category": "cat::support","#),
        ]);
        assert!(validate_floor_configuration(&converted_configuration(&document)).is_ok());
    }

    #[test]
    fn lines_told_apart_by_their_order_alone_are_refused_and_not_changed() {
        let document: String = earlier_document(&[
            (
                "haropa-email",
                r#""category": "cat::support", "only": { "client": "haropa", "by_email": true },"#,
            ),
            (
                "haropa",
                r#""category": "cat::support", "only": { "client": "haropa" },"#,
            ),
        ]);
        assert_eq!(
            validate_floor_configuration(&converted_configuration(&document))
                .only_placed_fault()
                .configuration_place
                .to_string(),
            "lines.haropa.only"
        );
    }

    #[test]
    fn everything_else_is_left_as_it_was_in_the_same_order() {
        assert_eq!(
            document_with_main_labels(
                r#"{"lines":{"zeta":{"name":"Zeta","category":"cat::zeta","steps":[{"expected_days":0.5,"places":1}]},"alpha":{"only":{"by_email":true,"no_other_category":false},"name":"Alpha"}},"features":{"source":"epic"}}"#
            )
            .unwrap(),
            r#"{"lines":{"zeta":{"name":"Zeta","main_label":"cat::zeta","steps":[{"expected_days":0.5,"places":1}]},"alpha":{"only":{"by_email":true},"name":"Alpha"}},"features":{"source":"epic"}}"#
        );
    }

    #[test]
    fn a_converted_document_is_not_converted_again() {
        let converted_document: String =
            document_with_main_labels(&document_with_a_line_for_no_other_category()).unwrap();
        assert_eq!(document_with_main_labels(&converted_document), None);
    }

    #[test]
    fn a_document_with_main_labels_is_not_converted() {
        let document: String = earlier_document(&[(
            "dev",
            r#""main_label": "cat::dev", "only": { "by_email": true },"#,
        )]);
        assert_eq!(document_with_main_labels(&document), None);
    }

    #[test]
    fn a_document_without_the_shape_of_a_configuration_is_not_converted() {
        for document in ["{}", "not JSON", r#"{ "lines": [] }"#] {
            assert_eq!(document_with_main_labels(document), None);
        }
    }
}
