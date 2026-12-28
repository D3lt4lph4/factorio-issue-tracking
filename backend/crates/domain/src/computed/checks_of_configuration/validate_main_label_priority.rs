use crate::computed::floor_plan::line_plan::LinePlan;
use crate::label::Label;

use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::{Validated, sound_unless};

/// The list orders main labels of lines, each once. It may leave some out.
pub fn validate_main_label_priority(
    main_label_priority: &[Label],
    lines: &[LinePlan],
) -> Validated<()> {
    let placed_faults: Vec<PlacedFault> = main_label_priority
        .iter()
        .enumerate()
        .filter_map(|(list_position, main_label): (usize, &Label)| {
            let configuration_fault: ConfigurationFault =
                if main_label_priority[..list_position].contains(main_label) {
                    ConfigurationFault::DuplicateMainLabelInPriority {
                        main_label: main_label.clone(),
                    }
                } else if lines
                    .iter()
                    .all(|line: &LinePlan| &line.main_label != main_label)
                {
                    ConfigurationFault::UnknownMainLabelInPriority {
                        main_label: main_label.clone(),
                    }
                } else {
                    return None;
                };
            Some(configuration_fault.at(
                ConfigurationPlace::section("main_label_priority").list_position(list_position),
            ))
        })
        .collect();
    sound_unless(placed_faults)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computed::checks_of_configuration::test_line::{LineBuilder, line};
    use crate::computed::checks_of_configuration::validated::faults_of;

    /// The faults of that list on a floor of the main labels `cat::dev`, `cat::support` and `kind::bug`.
    fn logged_faults(main_label_priority: &[&str]) -> Vec<String> {
        let lines: [LinePlan; 3] = [
            line("dev").of_main_label("cat::dev"),
            line("support").of_main_label("cat::support"),
            line("bugs").of_main_label("kind::bug"),
        ];
        let main_label_priority: Vec<Label> = main_label_priority
            .iter()
            .copied()
            .map(Label::from)
            .collect();
        faults_of(&validate_main_label_priority(&main_label_priority, &lines))
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn an_empty_priority_is_accepted() {
        assert!(logged_faults(&[]).is_empty());
    }

    #[test]
    fn a_priority_that_leaves_a_main_label_out_is_accepted() {
        assert!(logged_faults(&["kind::bug", "cat::dev"]).is_empty());
    }

    #[test]
    fn a_label_that_is_the_main_label_of_no_line_is_refused_at_its_position() {
        assert_eq!(
            logged_faults(&["cat::dev", "cat::nothing"]),
            [
                "main_label_priority[1]: main_label_priority lists `cat::nothing`, which is the main label of no line; write the main label of a line exactly, or remove it from the list"
            ]
        );
    }

    #[test]
    fn a_main_label_listed_twice_is_refused_at_the_second_position() {
        assert_eq!(
            logged_faults(&["cat::dev", "kind::bug", "cat::dev"]),
            ["main_label_priority[2]: main_label_priority lists `cat::dev` twice; keep it once"]
        );
    }

    #[test]
    fn a_main_label_shared_by_two_lines_is_listed_once() {
        let lines: [LinePlan; 2] = [
            line("haropa").of_main_label("cat::support"),
            line("support").of_main_label("cat::support"),
        ];
        assert!(validate_main_label_priority(&[Label::from("cat::support")], &lines).is_ok());
    }
}
