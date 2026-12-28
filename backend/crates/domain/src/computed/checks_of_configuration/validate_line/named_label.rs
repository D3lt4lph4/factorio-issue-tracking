use crate::label::Label;

use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;

/// What a step, an exit and a parked tank of a line all have: a name, shown on the floor, and the GitLab label that puts
/// a work item in it. Neither may be blank.
pub struct NamedLabel<'a> {
    pub line_key: &'a str,
    /// For the error message: `step`, `exit` or `parked tank`.
    pub line_part: &'static str,
    /// The place of the step, exit or parked tank in its list, from 0.
    pub list_position: usize,
    pub name: &'a str,
    pub label: &'a Label,
    pub configuration_place: ConfigurationPlace,
}

impl NamedLabel<'_> {
    pub fn faults(&self) -> Vec<PlacedFault> {
        [self.without_name(), self.without_label()].concat()
    }

    fn without_name(&self) -> Vec<PlacedFault> {
        if !self.name.trim().is_empty() {
            return vec![];
        }
        vec![
            ConfigurationFault::LinePartWithoutName {
                line_key: self.line_key.to_string(),
                line_part: self.line_part,
                line_part_number: self.line_part_number(),
            }
            .at(self.configuration_place.clone().key("name")),
        ]
    }

    fn without_label(&self) -> Vec<PlacedFault> {
        if !self.label.is_blank() {
            return vec![];
        }
        vec![
            ConfigurationFault::LinePartWithoutLabel {
                line_key: self.line_key.to_string(),
                line_part: self.line_part,
                line_part_number: self.line_part_number(),
            }
            .at(self.configuration_place.clone().key("label")),
        ]
    }

    /// The number the user counts the step, exit or parked tank by, from 1.
    fn line_part_number(&self) -> usize {
        self.list_position + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dropped_label() -> Label {
        Label::from("dev::dropped")
    }

    /// The second exit of the line `development`, sound when its label is.
    fn exit_labelled(label: &Label) -> NamedLabel<'_> {
        NamedLabel {
            line_key: "development",
            line_part: "exit",
            list_position: 1,
            name: "Dropped",
            label,
            configuration_place: ConfigurationPlace::line("development")
                .key("exits")
                .list_position(1),
        }
    }

    fn logged_faults(named_label: &NamedLabel) -> Vec<String> {
        named_label
            .faults()
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn a_name_with_a_label_has_no_fault() {
        assert!(exit_labelled(&dropped_label()).faults().is_empty());
    }

    #[test]
    fn a_blank_name_is_refused_at_the_name() {
        let label: Label = dropped_label();
        for blank_name in ["", "  "] {
            let named_label: NamedLabel = NamedLabel {
                name: blank_name,
                ..exit_labelled(&label)
            };
            assert_eq!(
                logged_faults(&named_label),
                [
                    "lines.development.exits[1].name: exit 2 of line `development` has no name; give it one"
                ]
            );
        }
    }

    #[test]
    fn a_blank_label_is_refused_at_the_label() {
        for blank_label in ["", "  "] {
            assert_eq!(
                logged_faults(&exit_labelled(&Label::from(blank_label))),
                [
                    "lines.development.exits[1].label: exit 2 of line `development` has no label; write the GitLab label that puts a work item in it"
                ]
            );
        }
    }

    #[test]
    fn a_blank_name_and_a_blank_label_are_two_faults() {
        let blank_label: Label = Label::from("");
        let named_label: NamedLabel = NamedLabel {
            name: "",
            ..exit_labelled(&blank_label)
        };
        assert_eq!(named_label.faults().len(), 2);
    }
}
