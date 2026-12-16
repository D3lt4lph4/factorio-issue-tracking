use factory_domain::line::{Line, LineDestination, Shipping};

use crate::error::ConfigError;

/// A line shipping by train is drawn as a column, which no other line can join: nothing feeds it.
pub fn validate_train_lines(lines: &[Line]) -> Result<(), ConfigError> {
    for feeder in lines {
        if let LineDestination::Feeds { line: target } = &feeder.destination
            && lines
                .iter()
                .any(|line| &line.key == target && line.ships_by == Shipping::Train)
        {
            return Err(ConfigError::TrainLineIsFed {
                line: target.clone(),
                feeder: feeder.key.clone(),
            });
        }
    }
    Ok(())
}

/// Every `feeds` names another existing line, and following `feeds` never loops back.
pub fn validate_feeds(lines: &[Line]) -> Result<(), ConfigError> {
    for line in lines {
        if let LineDestination::Feeds { line: target } = &line.destination {
            if target == &line.key {
                return Err(ConfigError::FeedsItself {
                    line: line.key.clone(),
                });
            }
            if !lines.iter().any(|other| &other.key == target) {
                return Err(ConfigError::FeedsUnknownLine {
                    line: line.key.clone(),
                    target: target.clone(),
                });
            }
        }
    }
    for start in lines {
        let mut path = vec![start.key.as_str()];
        let mut current = start;
        while let LineDestination::Feeds { line: target } = &current.destination {
            if path.contains(&target.as_str()) {
                path.push(target);
                return Err(ConfigError::FeedsCycle {
                    cycle: path
                        .iter()
                        .map(|key| format!("`{key}`"))
                        .collect::<Vec<_>>()
                        .join(" -> "),
                });
            }
            path.push(target);
            // Existence was checked above.
            current = lines
                .iter()
                .find(|other| &other.key == target)
                .expect("feeds target exists");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(key: &str, destination: LineDestination) -> Line {
        Line {
            key: key.to_string(),
            name: key.to_string(),
            steps: vec![],
            exits: vec![],
            storage: None,
            category: None,
            only: None,
            group: None,
            flows: factory_domain::line::ColumnFlow::Down,
            parked: vec![],
            ships_by: factory_domain::line::Shipping::Rocket,
            destination,
        }
    }

    fn feeds(key: &str, target: &str) -> Line {
        line(
            key,
            LineDestination::Feeds {
                line: target.to_string(),
            },
        )
    }

    fn ends(key: &str) -> Line {
        line(
            key,
            LineDestination::EndsAt {
                state: "done".to_string(),
            },
        )
    }

    #[test]
    fn chain_ending_in_an_end_is_accepted() {
        assert!(validate_feeds(&[feeds("a", "b"), feeds("b", "c"), ends("c")]).is_ok());
    }

    #[test]
    fn unknown_target_is_rejected() {
        let error = validate_feeds(&[feeds("a", "nowhere")]).unwrap_err();
        assert!(error.to_string().contains("`nowhere`"));
    }

    #[test]
    fn feeding_itself_is_rejected() {
        let error = validate_feeds(&[feeds("a", "a")]).unwrap_err();
        assert!(matches!(error, ConfigError::FeedsItself { .. }));
    }

    #[test]
    fn cycle_is_rejected() {
        let error =
            validate_feeds(&[feeds("a", "b"), feeds("b", "c"), feeds("c", "a")]).unwrap_err();
        assert!(matches!(error, ConfigError::FeedsCycle { .. }));
        assert!(error.to_string().contains("`a` -> `b` -> `c` -> `a`"));
    }
}
