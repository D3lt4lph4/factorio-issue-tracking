//! Reads the documents stored while each line shipping by train said which way it flows, which its factory says now.

use crate::stored_document::{document_of, written_in_document};
use crate::written_floor_configuration::{WrittenFactory, WrittenFloorConfiguration, WrittenLine};

/// The way a line shipping by train flowed when it said nothing.
const UNWRITTEN_LINE_FLOW: &str = "down";

/// The document with the direction of the lines shipping by train on their factories; everything else, the order of the
/// lines included, is as it was. `None` when nothing is to move: every document written since then, a converted one too.
///
/// A factory whose lines shipping by train flow opposite ways is left as it is, for the checks to refuse.
pub fn document_with_flows_on_factories(document: &str) -> Option<String> {
    let mut written_floor_configuration: WrittenFloorConfiguration =
        written_in_document(document).ok()?;
    let WrittenFloorConfiguration {
        written_factories,
        lines: written_lines,
        ..
    }: &mut WrittenFloorConfiguration = &mut written_floor_configuration;
    let mut some_flow_moved: bool = false;
    for written_factory in written_factories {
        let mut written_train_lines: Vec<&mut WrittenLine> = written_lines
            .values_mut()
            .filter(|written_line: &&mut WrittenLine| {
                is_train_line_of(written_line, written_factory)
            })
            .collect();
        some_flow_moved |= move_flow_to_factory(&mut written_train_lines, written_factory);
    }
    some_flow_moved.then(|| document_of(&written_floor_configuration))
}

/// Whether there was a direction to move: a factory that says its own has none to take, nor has one without a train line.
fn move_flow_to_factory(
    written_train_lines: &mut [&mut WrittenLine],
    written_factory: &mut WrittenFactory,
) -> bool {
    if written_factory.flows.is_some() {
        return false;
    }
    let Some(shared_flow): Option<String> = shared_flow(written_train_lines) else {
        return false;
    };
    written_factory.flows = Some(shared_flow);
    for written_train_line in written_train_lines {
        written_train_line.flows = None;
    }
    true
}

/// `None` when there is no line, or when two flow opposite ways.
fn shared_flow(written_train_lines: &[&mut WrittenLine]) -> Option<String> {
    let (first_line, later_lines): (&&mut WrittenLine, &[&mut WrittenLine]) =
        written_train_lines.split_first()?;
    let first_flow: &str = line_flow(first_line);
    later_lines
        .iter()
        .all(|written_train_line: &&mut WrittenLine| line_flow(written_train_line) == first_flow)
        .then(|| first_flow.to_string())
}

fn line_flow(written_train_line: &WrittenLine) -> &str {
    written_train_line
        .flows
        .as_deref()
        .unwrap_or(UNWRITTEN_LINE_FLOW)
}

fn is_train_line_of(written_line: &WrittenLine, written_factory: &WrittenFactory) -> bool {
    let line_factory_name: Option<&str> = written_line.factory_name.as_deref().map(str::trim);
    written_line.ships_by.as_deref() == Some("train")
        && line_factory_name == Some(written_factory.name.trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate_floor_configuration::validate_floor_configuration;

    /// As stored by an earlier version: `Main` holds a rocket line, `Up` two columns flowing up, `Down` one that says
    /// nothing and one that says `down`. The lines are neither in alphabetical order nor in that of the factories.
    const EARLIER_DOCUMENT: &str = r#"{
        "gitlab": { "groups": ["acme"], "projects": [] },
        "features": { "source": "epic" },
        "factories": [
            { "name": "Main", "zone": "A1" }, { "name": "Up", "zone": "B1" }, { "name": "Down", "zone": "B2" }
        ],
        "lines": {
            "zeta": { "name": "Zeta", "main_label": "cat::zeta", "factory": "Down", "ships_by": "train", "ends_at": "done", "group": "Ours",
                "steps": [{ "name": "Doing", "label": "zeta::doing", "place_count": 1, "expected_days": 1 }] },
            "mail": { "name": "Mail", "main_label": "cat::mail", "factory": "Up", "ships_by": "train", "flows": "up", "ends_at": "done",
                "steps": [{ "name": "Doing", "label": "mail::doing", "place_count": 1, "expected_days": 1 }] },
            "development": { "name": "Development", "main_label": "cat::development", "factory": "Main", "ends_at": "released",
                "steps": [{ "name": "Doing", "label": "dev::doing", "place_count": 1, "expected_days": 1 }] },
            "calls": { "name": "Calls", "main_label": "cat::calls", "factory": " Up ", "ships_by": "train", "flows": "up", "ends_at": "done",
                "steps": [{ "name": "Doing", "label": "calls::doing", "place_count": 1, "expected_days": 1 }] },
            "alpha": { "name": "Alpha", "main_label": "cat::alpha", "factory": "Down", "ships_by": "train", "flows": "down", "ends_at": "done",
                "steps": [{ "name": "Doing", "label": "alpha::doing", "place_count": 1, "expected_days": 1 }] }
        }
    }"#;

    fn converted_configuration(document: &str) -> WrittenFloorConfiguration {
        let converted_document: String = document_with_flows_on_factories(document).unwrap();
        written_in_document(&converted_document).unwrap()
    }

    /// `None` when the factory says nothing of its direction.
    fn flow_of_factory<'a>(
        written_floor_configuration: &'a WrittenFloorConfiguration,
        factory_name: &str,
    ) -> Option<&'a str> {
        written_floor_configuration
            .written_factories
            .iter()
            .find(|written_factory: &&WrittenFactory| written_factory.name == factory_name)
            .unwrap()
            .flows
            .as_deref()
    }

    #[test]
    fn a_factory_takes_the_way_its_train_lines_flow() {
        let written_floor_configuration: WrittenFloorConfiguration =
            converted_configuration(EARLIER_DOCUMENT);
        assert_eq!(
            flow_of_factory(&written_floor_configuration, "Up"),
            Some("up")
        );
    }

    #[test]
    fn a_train_line_that_says_nothing_counts_as_flowing_down() {
        let written_floor_configuration: WrittenFloorConfiguration =
            converted_configuration(EARLIER_DOCUMENT);
        assert_eq!(
            flow_of_factory(&written_floor_configuration, "Down"),
            Some("down")
        );
    }

    #[test]
    fn a_factory_without_a_train_line_is_given_no_direction() {
        let written_floor_configuration: WrittenFloorConfiguration =
            converted_configuration(EARLIER_DOCUMENT);
        assert_eq!(flow_of_factory(&written_floor_configuration, "Main"), None);
    }

    #[test]
    fn no_line_of_a_converted_document_says_which_way_it_flows() {
        let written_floor_configuration: WrittenFloorConfiguration =
            converted_configuration(EARLIER_DOCUMENT);
        assert!(
            written_floor_configuration
                .lines
                .values()
                .all(|written_line: &WrittenLine| written_line.flows.is_none())
        );
    }

    #[test]
    fn a_converted_document_differs_only_by_the_flows() {
        let mut earlier_configuration: WrittenFloorConfiguration =
            written_in_document(EARLIER_DOCUMENT).unwrap();
        let mut converted_configuration: WrittenFloorConfiguration =
            converted_configuration(EARLIER_DOCUMENT);
        for written_line in earlier_configuration.lines.values_mut() {
            written_line.flows = None;
        }
        for written_factory in &mut converted_configuration.written_factories {
            written_factory.flows = None;
        }
        // Compared as documents: unlike the maps themselves, their text also tells the order of the lines.
        assert_eq!(
            document_of(&converted_configuration),
            document_of(&earlier_configuration)
        );
    }

    #[test]
    fn a_converted_document_passes_the_checks() {
        let written_floor_configuration: WrittenFloorConfiguration =
            converted_configuration(EARLIER_DOCUMENT);
        assert!(validate_floor_configuration(&written_floor_configuration).is_ok());
    }

    #[test]
    fn a_converted_document_is_not_converted_again() {
        let converted_document: String =
            document_with_flows_on_factories(EARLIER_DOCUMENT).unwrap();
        assert_eq!(document_with_flows_on_factories(&converted_document), None);
    }

    #[test]
    fn a_document_without_a_train_line_is_not_converted() {
        let document: String = EARLIER_DOCUMENT
            .replace(r#""ships_by": "train", "flows": "up","#, "")
            .replace(r#""ships_by": "train", "flows": "down","#, "")
            .replace(r#""ships_by": "train","#, "");
        assert_eq!(document_with_flows_on_factories(&document), None);
    }

    #[test]
    fn a_factory_whose_train_lines_flow_opposite_ways_is_left_as_it_is() {
        let document: String =
            EARLIER_DOCUMENT.replacen(r#""flows": "up""#, r#""flows": "down""#, 1);
        let written_floor_configuration: WrittenFloorConfiguration =
            converted_configuration(&document);
        assert_eq!(flow_of_factory(&written_floor_configuration, "Up"), None);
        assert_eq!(
            written_floor_configuration.lines["mail"].flows.as_deref(),
            Some("down")
        );
    }

    #[test]
    fn a_document_without_the_shape_of_a_configuration_is_not_converted() {
        assert_eq!(document_with_flows_on_factories("{}"), None);
    }
}
