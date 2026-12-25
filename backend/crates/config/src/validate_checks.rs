use factory_domain::check::{ALL_LINES, Check};
use factory_domain::line::Line;
use regex::Regex;

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::validated::{Validated, all_sound, sound_unless};
use crate::written_floor_configuration::WrittenCheck;

/// Everything about the checks that can be told without looking at the lines.
pub fn validate_checks(written_checks: &[WrittenCheck]) -> Validated<Vec<Check>> {
    all_sound(
        written_checks
            .iter()
            .enumerate()
            .map(|(check_index, written_check)| validate_check(check_index, written_check)),
    )
}

/// A check needs a name and a pattern that is a regular expression.
fn validate_check(check_index: usize, written_check: &WrittenCheck) -> Validated<Check> {
    let mut placed_faults = vec![];
    if written_check.name.trim().is_empty() {
        placed_faults.push(
            ConfigurationFault::CheckWithoutName {
                check_number: check_index + 1,
            }
            .at(check_place(check_index).key("name")),
        );
    }
    if let Err(source) = Regex::new(&written_check.pattern) {
        placed_faults.push(
            ConfigurationFault::InvalidPattern {
                check_name: written_check.name.clone(),
                source,
            }
            .at(check_place(check_index).key("pattern")),
        );
    }
    sound_unless(placed_faults)?;
    Ok(Check {
        name: written_check.name.clone(),
        applies_to: written_check.applies_to.clone(),
        pattern: written_check.pattern.clone(),
    })
}

/// A check applies to all lines or to one that exists.
pub fn validate_check_scopes(checks: &[Check], lines: &[Line]) -> Validated<()> {
    let placed_faults = checks
        .iter()
        .enumerate()
        .filter(|(_, check)| {
            check.applies_to != ALL_LINES && !lines.iter().any(|line| line.key == check.applies_to)
        })
        .map(|(check_index, check)| {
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
    use crate::test_refused_configuration::RefusedConfiguration;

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
    fn a_check_applying_to_every_line_is_accepted() {
        assert_eq!(validate_checks(&[task_check()]).unwrap().len(), 1);
        assert!(validate_check_scopes(&[check_applying_to("all")], &[]).is_ok());
    }

    #[test]
    fn a_check_with_a_blank_name_is_refused_at_its_name() {
        for blank_name in ["", "  "] {
            let written_check = WrittenCheck {
                name: blank_name.to_string(),
                ..task_check()
            };
            let placed_fault = validate_checks(&[task_check(), written_check]).only_placed_fault();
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
        let written_check = WrittenCheck {
            pattern: "TASK-(".to_string(),
            ..task_check()
        };
        let configuration_fault = validate_checks(&[written_check]).only_fault();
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
        let check = check_applying_to("nowhere");
        let configuration_fault = validate_check_scopes(&[check], &[]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::UnknownCheckScope { .. }
        ));
    }
}
