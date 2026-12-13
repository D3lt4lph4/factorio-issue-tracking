use std::collections::HashMap;

use factory_domain::line::Line;

use crate::error::ConfigError;

/// Every step and exit label must be unique across all lines.
pub fn validate_labels(lines: &[Line]) -> Result<(), ConfigError> {
    let mut seen: HashMap<&str, String> = HashMap::new();
    for line in lines {
        let owners = line
            .steps
            .iter()
            .map(|step| {
                (
                    step.label.as_str(),
                    format!("step `{}` of line `{}`", step.name, line.key),
                )
            })
            .chain(line.exits.iter().map(|exit| {
                (
                    exit.label.as_str(),
                    format!("exit `{}` of line `{}`", exit.name, line.key),
                )
            }));
        for (label, owner) in owners {
            if let Some(first) = seen.insert(label, owner.clone()) {
                return Err(ConfigError::DuplicateLabel {
                    label: label.to_string(),
                    first,
                    second: owner,
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use factory_domain::line::{Exit, LineDestination};
    use factory_domain::step::Step;

    fn line(key: &str, step_label: &str, exit_label: &str) -> Line {
        Line {
            key: key.to_string(),
            name: key.to_string(),
            steps: vec![Step {
                name: "Step".to_string(),
                label: step_label.to_string(),
                places: 1,
                expected_days: 1.0,
                requires: vec![],
            }],
            exits: vec![Exit {
                name: "Exit".to_string(),
                label: exit_label.to_string(),
            }],
            destination: LineDestination::EndsAt {
                state: "done".to_string(),
            },
        }
    }

    #[test]
    fn distinct_labels_are_accepted() {
        assert!(
            validate_labels(&[line("a", "a::one", "a::out"), line("b", "b::one", "b::out")])
                .is_ok()
        );
    }

    #[test]
    fn duplicate_between_two_lines_is_rejected() {
        let error =
            validate_labels(&[line("a", "x::one", "a::out"), line("b", "x::one", "b::out")])
                .unwrap_err();
        assert!(error.to_string().contains("`x::one`"));
        assert!(error.to_string().contains("line `b`"));
    }

    #[test]
    fn duplicate_between_step_and_exit_is_rejected() {
        let error = validate_labels(&[line("a", "a::one", "a::one")]).unwrap_err();
        assert!(matches!(error, ConfigError::DuplicateLabel { .. }));
    }
}
