use factory_domain::check::Check;
use factory_domain::line::Line;
use regex::Regex;

use crate::error::ConfigError;
use crate::floor_configuration_file::CheckFile;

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

    /// A check that applies to every line and asks for a task identifier.
    fn task_check() -> CheckFile {
        CheckFile {
            name: "Task identifier".to_string(),
            applies_to: "all".to_string(),
            pattern: "TASK-\\d+".to_string(),
        }
    }

    #[test]
    fn a_check_applying_to_every_line_is_accepted() {
        assert_eq!(validate_checks(&[task_check()], &[]).unwrap().len(), 1);
    }

    #[test]
    fn a_pattern_that_does_not_compile_is_rejected_naming_the_check() {
        let check_file = CheckFile {
            pattern: "TASK-(".to_string(),
            ..task_check()
        };
        let config_error = validate_checks(&[check_file], &[]).unwrap_err();
        assert!(matches!(config_error, ConfigError::InvalidPattern { .. }));
        assert!(config_error.to_string().contains("`Task identifier`"));
    }

    #[test]
    fn a_check_applying_to_an_unknown_line_is_rejected() {
        let check_file = CheckFile {
            applies_to: "nowhere".to_string(),
            ..task_check()
        };
        let config_error = validate_checks(&[check_file], &[]).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::UnknownCheckScope { .. }
        ));
    }
}
