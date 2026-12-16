use std::collections::HashMap;

use factory_domain::line::Line;

use crate::error::ConfigError;

/// A step, exit, storage or parked label belongs to one line, unless the lines sharing it are told apart: a later line may
/// reuse a label of an earlier one that is only for some work items (it has an `only`), and takes what that one leaves.
pub fn validate_labels(lines: &[Line]) -> Result<(), ConfigError> {
    // For each label, who used it last: its description, its line, and whether that line takes every work item.
    let mut seen: HashMap<&str, (String, &str, bool)> = HashMap::new();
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
            }))
            .chain(line.storage.iter().map(|storage| {
                (
                    storage.label.as_str(),
                    format!("storage `{}` of line `{}`", storage.name, line.key),
                )
            }))
            .chain(line.parked.iter().map(|parked| {
                (
                    parked.label.as_str(),
                    format!("parked tank `{}` of line `{}`", parked.name, line.key),
                )
            }));
        for (label, owner) in owners {
            let takes_all = line.only.is_none();
            if let Some((first, first_line, first_takes_all)) =
                seen.insert(label, (owner.clone(), &line.key, takes_all))
                && (first_line == line.key || first_takes_all)
            {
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
    use factory_domain::storage::Storage;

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
            storage: None,
            category: None,
            only: None,
            group: None,
            flows: factory_domain::line::ColumnFlow::Down,
            parked: vec![],
            ships_by: factory_domain::line::Shipping::Rocket,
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

    #[test]
    fn duplicate_between_storage_and_step_is_rejected() {
        let mut first = line("a", "a::one", "a::out");
        let second = line("b", "b::one", "b::out");
        first.storage = Some(Storage {
            name: "Backlog".to_string(),
            label: "b::one".to_string(),
            capacity: None,
            priority_prefix: "priority::".to_string(),
        });
        let error = validate_labels(&[first, second]).unwrap_err();
        assert!(error.to_string().contains("storage `Backlog` of line `a`"));
        assert!(error.to_string().contains("step `Step` of line `b`"));
    }
}
