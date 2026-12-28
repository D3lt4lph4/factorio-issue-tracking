use std::fmt;

use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::Validated;
use crate::computed::floor_plan::FloorConfiguration;

/// Whether a configuration passes the checks.
#[derive(Debug, PartialEq)]
pub enum ConfigurationVerdict {
    Accepted,
    /// Each check that refuses it once, in the order of `RefusingCheck`.
    Refused {
        refusing_checks: Vec<RefusingCheck>,
    },
}

/// The checks that the model has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RefusingCheck {
    /// Two lines could take the same work item.
    ClashingLines,
    /// The priority lists a label twice, or one that is the main label of no line.
    FaultyPriority,
}

impl ConfigurationVerdict {
    pub fn parse(verdict: &str) -> ConfigurationVerdict {
        let words: Vec<&str> = verdict.split(' ').collect();
        match words.as_slice() {
            ["accepted"] => ConfigurationVerdict::Accepted,
            ["refused", check_names @ ..] if !check_names.is_empty() => {
                ConfigurationVerdict::Refused {
                    refusing_checks: check_names
                        .iter()
                        .copied()
                        .map(RefusingCheck::parse)
                        .collect(),
                }
            }
            _ => panic!("not a verdict on a configuration: {verdict}"),
        }
    }

    pub fn of_code(
        validated_floor_configuration: &Validated<FloorConfiguration>,
    ) -> ConfigurationVerdict {
        let Err(placed_faults): &Validated<FloorConfiguration> = validated_floor_configuration
        else {
            return ConfigurationVerdict::Accepted;
        };
        let mut refusing_checks: Vec<RefusingCheck> =
            placed_faults.iter().map(RefusingCheck::finding).collect();
        refusing_checks.sort();
        refusing_checks.dedup();
        ConfigurationVerdict::Refused { refusing_checks }
    }
}

impl RefusingCheck {
    fn parse(check_name: &str) -> RefusingCheck {
        match check_name {
            "clashing_lines" => RefusingCheck::ClashingLines,
            "faulty_priority" => RefusingCheck::FaultyPriority,
            _ => panic!("not a check of the model: {check_name}"),
        }
    }

    /// The check that finds this fault. Any other fault is one of the configuration built for the comparison, not a
    /// difference with the model.
    fn finding(placed_fault: &PlacedFault) -> RefusingCheck {
        match placed_fault.configuration_fault {
            ConfigurationFault::TwoUnrestrictedLinesOfMainLabel { .. }
            | ConfigurationFault::OverlappingRestrictionsOfMainLabel { .. } => {
                RefusingCheck::ClashingLines
            }
            ConfigurationFault::DuplicateMainLabelInPriority { .. }
            | ConfigurationFault::UnknownMainLabelInPriority { .. } => {
                RefusingCheck::FaultyPriority
            }
            _ => panic!("a fault that the model knows nothing of: {placed_fault}"),
        }
    }
}

impl fmt::Display for ConfigurationVerdict {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigurationVerdict::Accepted => write!(formatter, "accepted"),
            ConfigurationVerdict::Refused { refusing_checks } => {
                let reasons: Vec<&str> = refusing_checks
                    .iter()
                    .map(|refusing_check: &RefusingCheck| match refusing_check {
                        RefusingCheck::ClashingLines => "two lines could take the same work item",
                        RefusingCheck::FaultyPriority => {
                            "the priority lists a label twice or one of no line"
                        }
                    })
                    .collect();
                write!(formatter, "refused: {}", reasons.join("; "))
            }
        }
    }
}
