use crate::aggregates::floor_configuration::check::Check;
use crate::aggregates::floor_configuration::check_scope::CheckScope;
use crate::computed::floor_plan::line_plan::LinePlan;
use regex::Regex;

use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::{Validated, all_sound, sound_unless};

/// Everything about the checks that can be told without looking at the lines.
pub fn validate_checks(checks: &[Check]) -> Validated<Vec<Check>> {
    all_sound(
        checks
            .iter()
            .enumerate()
            .map(|(check_index, check): (usize, &Check)| {
                validate_check(check_place(check_index), check_index + 1, check)
            }),
    )
}

/// A check needs a name and a pattern that is a regular expression.
fn validate_check(
    check_place: ConfigurationPlace,
    check_number: usize,
    check: &Check,
) -> Validated<Check> {
    sound_unless(
        [
            check_without_name(&check_place, check_number, check),
            invalid_pattern(&check_place, check),
        ]
        .concat(),
    )?;
    Ok(check.clone())
}

fn check_without_name(
    check_place: &ConfigurationPlace,
    check_number: usize,
    check: &Check,
) -> Vec<PlacedFault> {
    if !check.name.trim().is_empty() {
        return vec![];
    }
    vec![ConfigurationFault::CheckWithoutName { check_number }.at(check_place.clone().key("name"))]
}

fn invalid_pattern(check_place: &ConfigurationPlace, check: &Check) -> Vec<PlacedFault> {
    let Err(source): Result<Regex, regex::Error> = Regex::new(&check.pattern) else {
        return vec![];
    };
    vec![
        ConfigurationFault::InvalidPattern {
            check_name: check.name.clone(),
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
        .filter_map(|(check_index, check): (usize, &Check)| {
            let CheckScope::OneLine { line_key } = &check.applies_to else {
                return None;
            };
            if lines.iter().any(|line: &LinePlan| line.key == *line_key) {
                return None;
            }
            let unknown_check_scope: ConfigurationFault = ConfigurationFault::UnknownCheckScope {
                check_name: check.name.clone(),
                check_scope: line_key.clone(),
            };
            Some(unknown_check_scope.at(check_place(check_index).key("applies_to")))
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
    fn task_check() -> Check {
        Check {
            name: "Task identifier".to_string(),
            applies_to: CheckScope::EveryLine,
            pattern: "TASK-\\d+".to_string(),
        }
    }

    fn check_applying_to(check_scope: CheckScope) -> Check {
        Check {
            name: "Task identifier".to_string(),
            applies_to: check_scope,
            pattern: "TASK-\\d+".to_string(),
        }
    }

    #[test]
    fn a_check_with_a_name_and_a_valid_pattern_is_accepted() {
        assert_eq!(validate_checks(&[task_check()]).unwrap().len(), 1);
    }

    #[test]
    fn a_check_may_apply_to_every_line() {
        assert!(validate_check_scopes(&[check_applying_to(CheckScope::EveryLine)], &[]).is_ok());
    }

    #[test]
    fn a_check_with_a_blank_name_is_refused_at_its_place_in_the_list() {
        for blank_name in ["", "  "] {
            let check: Check = Check {
                name: blank_name.to_string(),
                ..task_check()
            };
            let placed_fault: PlacedFault =
                validate_checks(&[task_check(), check]).only_placed_fault();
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
        let check: Check = Check {
            pattern: "TASK-(".to_string(),
            ..task_check()
        };
        let configuration_fault: ConfigurationFault = validate_checks(&[check]).only_fault();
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
        let check: Check = check_applying_to(CheckScope::OneLine {
            line_key: "nowhere".to_string(),
        });
        let configuration_fault: ConfigurationFault =
            validate_check_scopes(&[check], &[]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::UnknownCheckScope { .. }
        ));
    }
}
