use factory_domain::check::Check;
use factory_domain::line::Line;
use regex::Regex;

use crate::error::ConfigError;
use crate::factory_file::CheckFile;

pub fn validate_checks(
    check_files: &[CheckFile],
    lines: &[Line],
) -> Result<Vec<Check>, ConfigError> {
    check_files
        .iter()
        .map(|check_file| {
            Regex::new(&check_file.pattern).map_err(|source| ConfigError::InvalidPattern {
                check_name: check_file.name.clone(),
                source,
            })?;
            if check_file.applies_to != "all"
                && !lines.iter().any(|line| line.key == check_file.applies_to)
            {
                return Err(ConfigError::UnknownCheckScope {
                    check_name: check_file.name.clone(),
                    check_scope: check_file.applies_to.clone(),
                });
            }
            Ok(Check {
                name: check_file.name.clone(),
                applies_to: check_file.applies_to.clone(),
                pattern: check_file.pattern.clone(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(applies_to: &str, pattern: &str) -> CheckFile {
        CheckFile {
            name: "Task identifier".to_string(),
            applies_to: applies_to.to_string(),
            pattern: pattern.to_string(),
        }
    }

    #[test]
    fn valid_check_is_accepted() {
        assert_eq!(
            validate_checks(&[check("all", "TASK-\\d+")], &[])
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn invalid_regex_is_rejected() {
        let error = validate_checks(&[check("all", "TASK-(")], &[]).unwrap_err();
        assert!(matches!(error, ConfigError::InvalidPattern { .. }));
        assert!(error.to_string().contains("`Task identifier`"));
    }

    #[test]
    fn unknown_scope_is_rejected() {
        let error = validate_checks(&[check("nowhere", "x")], &[]).unwrap_err();
        assert!(matches!(error, ConfigError::UnknownCheckScope { .. }));
    }
}
