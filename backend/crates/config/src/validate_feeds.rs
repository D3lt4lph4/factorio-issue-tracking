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
    use crate::test_line::{LineBuilder, line};

    #[test]
    fn a_chain_of_lines_whose_last_ends_is_accepted() {
        let lines = [line("a").feeding("b"), line("b").feeding("c"), line("c")];
        assert!(validate_feeds(&lines).is_ok());
    }

    #[test]
    fn a_line_feeding_an_unknown_line_is_rejected_naming_it() {
        let config_error = validate_feeds(&[line("a").feeding("nowhere")]).unwrap_err();
        assert!(config_error.to_string().contains("`nowhere`"));
    }

    #[test]
    fn a_line_feeding_itself_is_rejected() {
        let config_error = validate_feeds(&[line("a").feeding("a")]).unwrap_err();
        assert!(matches!(config_error, ConfigError::FeedsItself { .. }));
    }

    #[test]
    fn a_cycle_of_lines_is_rejected_naming_every_line() {
        let lines = [
            line("a").feeding("b"),
            line("b").feeding("c"),
            line("c").feeding("a"),
        ];
        let config_error = validate_feeds(&lines).unwrap_err();
        assert!(matches!(config_error, ConfigError::FeedsCycle { .. }));
        assert!(
            config_error
                .to_string()
                .contains("`a` -> `b` -> `c` -> `a`")
        );
    }
}
