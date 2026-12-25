use factory_domain::line::{Line, LineDestination};

use crate::error::ConfigError;

/// Every `feeds` names another existing line, and following `feeds` never loops back.
pub fn validate_feeds(lines: &[Line]) -> Result<(), ConfigError> {
    refuse_invalid_targets(lines)?;
    refuse_cycles(lines)
}

fn refuse_invalid_targets(lines: &[Line]) -> Result<(), ConfigError> {
    for line in lines {
        if let LineDestination::Feeds {
            line: target_line_key,
        } = &line.destination
        {
            if target_line_key == &line.key {
                return Err(ConfigError::FeedsItself {
                    line_key: line.key.clone(),
                });
            }
            if !lines.iter().any(|other| &other.key == target_line_key) {
                return Err(ConfigError::FeedsUnknownLine {
                    line_key: line.key.clone(),
                    target_line_key: target_line_key.clone(),
                });
            }
        }
    }
    Ok(())
}

/// Follows `feeds` from every line; every target must exist.
fn refuse_cycles(lines: &[Line]) -> Result<(), ConfigError> {
    for start in lines {
        let mut line_keys_followed = vec![start.key.as_str()];
        let mut followed_line = start;
        while let LineDestination::Feeds {
            line: target_line_key,
        } = &followed_line.destination
        {
            let loops_back = line_keys_followed.contains(&target_line_key.as_str());
            line_keys_followed.push(target_line_key);
            if loops_back {
                return Err(ConfigError::FeedsCycle {
                    cycle: cycle_text(&line_keys_followed),
                });
            }
            followed_line = lines
                .iter()
                .find(|other| &other.key == target_line_key)
                .expect("feeds target exists");
        }
    }
    Ok(())
}

/// For example "`a` -> `b` -> `a`".
fn cycle_text(line_keys: &[&str]) -> String {
    line_keys
        .iter()
        .map(|line_key| format!("`{line_key}`"))
        .collect::<Vec<_>>()
        .join(" -> ")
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
