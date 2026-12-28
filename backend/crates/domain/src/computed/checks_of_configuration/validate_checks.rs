use crate::aggregates::floor_configuration::check::{ALL_LINES, Check};
use crate::computed::floor_plan::line_plan::LinePlan;
use regex::Regex;

use crate::aggregates::floor_configuration::written_floor_configuration::WrittenCheck;
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::{Validated, all_sound, sound_unless};

/// Everything about the checks that can be told without looking at the lines.
pub fn validate_checks(written_checks: &[WrittenCheck]) -> Validated<Vec<Check>> {
    all_sound(written_checks.iter().enumerate().map(
        |(check_index, written_check): (usize, &WrittenCheck)| {
            validate_check(check_place(check_index), check_index + 1, written_check)
        },
    ))
}

/// A check needs a name and a pattern that is a regular expression.
fn validate_check(
    check_place: ConfigurationPlace,
    check_number: usize,
    written_check: &WrittenCheck,
) -> Validated<Check> {
    sound_unless(
        [
            check_without_name(&check_place, check_number, written_check),
            invalid_pattern(&check_place, written_check),
        ]
        .concat(),
    )?;
    Ok(Check {
        name: written_check.name.clone(),
        applies_to: written_check.applies_to.clone(),
        pattern: written_check.pattern.clone(),
    })
}

fn check_without_name(
    check_place: &ConfigurationPlace,
    check_number: usize,
    written_check: &WrittenCheck,
) -> Vec<PlacedFault> {
    if !written_check.name.trim().is_empty() {
        return vec![];
    }
    vec![ConfigurationFault::CheckWithoutName { check_number }.at(check_place.clone().key("name"))]
}

fn invalid_pattern(
    check_place: &ConfigurationPlace,
    written_check: &WrittenCheck,
) -> Vec<PlacedFault> {
    let Err(source): Result<Regex, regex::Error> = Regex::new(&written_check.pattern) else {
        return vec![];
    };
    vec![
        ConfigurationFault::InvalidPattern {
            check_name: written_check.name.clone(),
            source,
        }
        .at(check_place.clone().key("pattern")),
    ]
}

/// A check applies to all lines or to one that exists.
pub fn validate_check_scopes(checks: &[Check], lines: &[LinePlan]) -> Validated<()> {
    let placed_faults: Vec<PlacedFault> = checks
        .iter()
        .enumerate()
        .filter(|(_, check): &(usize, &Check)| {
            check.applies_to != ALL_LINES
                && !lines
                    .iter()
                    .any(|line: &LinePlan| line.key == check.applies_to)
        })
        .map(|(check_index, check): (usize, &Check)| {
            ConfigurationFault::UnknownCheckScope {
                check_name: check.name.clone(),
                check_scope: check.applies_to.clone(),
            }
            .at(check_place(check_index).key("applies_to"))
        })
        .collect();
    sound_unless(placed_faults)
}

fn check_place(check_index: usize) -> ConfigurationPlace {
    ConfigurationPlace::section("checks").list_position(check_index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;

    /// A check that applies to every line and asks for a task identifier.
    fn task_check() -> WrittenCheck {
        WrittenCheck {
            name: "Task identifier".to_string(),
            applies_to: "all".to_string(),
            pattern: "TASK-\\d+".to_string(),
        }
    }

    fn check_applying_to(check_scope: &str) -> Check {
        Check {
            name: "Task identifier".to_string(),
            applies_to: check_scope.to_string(),
            pattern: "TASK-\\d+".to_string(),
        }
    }

    #[test]
    fn a_check_with_a_name_and_a_valid_pattern_is_accepted() {
        assert_eq!(validate_checks(&[task_check()]).unwrap().len(), 1);
    }

    #[test]
    fn a_check_may_apply_to_every_line() {
        assert!(validate_check_scopes(&[check_applying_to("all")], &[]).is_ok());
    }

    #[test]
    fn a_check_with_a_blank_name_is_refused_at_its_place_in_the_list() {
        for blank_name in ["", "  "] {
            let written_check: WrittenCheck = WrittenCheck {
                name: blank_name.to_string(),
                ..task_check()
            };
            let placed_fault: PlacedFault =
                validate_checks(&[task_check(), written_check]).only_placed_fault();
            assert!(matches!(
                placed_fault.configuration_fault,
                ConfigurationFault::CheckWithoutName { check_number: 2 }
            ));
            assert_eq!(
                placed_fault.configuration_place.to_string(),
                "checks[1].name"
            );
        }
    }

    #[test]
    fn a_pattern_that_does_not_compile_is_rejected_naming_the_check() {
        let written_check: WrittenCheck = WrittenCheck {
            pattern: "TASK-(".to_string(),
            ..task_check()
        };
        let configuration_fault: ConfigurationFault =
            validate_checks(&[written_check]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::InvalidPattern { .. }
        ));
        assert!(
            configuration_fault
                .to_string()
                .contains("`Task identifier`")
        );
    }

    #[test]
    fn a_check_applying_to_an_unknown_line_is_rejected() {
        let check: Check = check_applying_to("nowhere");
        let configuration_fault: ConfigurationFault =
            validate_check_scopes(&[check], &[]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::UnknownCheckScope { .. }
        ));
    }
}
