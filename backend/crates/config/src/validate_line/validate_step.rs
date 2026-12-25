use factory_domain::step::{Step, StepRequirement};

use crate::error::ConfigError;
use crate::floor_configuration_file::StepFile;

/// A step needs at least one place, a positive number of expected days, and known requirements.
pub fn validate_step(line_key: &str, step_file: &StepFile) -> Result<Step, ConfigError> {
    if step_file.places < 1 {
        return Err(ConfigError::PlacesBelowOne {
            line_key: line_key.to_string(),
            step_name: step_file.name.clone(),
            places: step_file.places,
        });
    }
    // Not `<= 0.0`: NaN must be rejected too.
    if step_file.expected_days.is_nan() || step_file.expected_days <= 0.0 {
        return Err(ConfigError::ExpectedDaysNotPositive {
            line_key: line_key.to_string(),
            step_name: step_file.name.clone(),
            expected_days: step_file.expected_days,
        });
    }
    let requires = step_file
        .requires
        .iter()
        .map(|requirement| {
            StepRequirement::from_config_name(requirement).ok_or_else(|| {
                ConfigError::UnknownRequirement {
                    line_key: line_key.to_string(),
                    step_name: step_file.name.clone(),
                    requirement: requirement.clone(),
                }
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Step {
        name: step_file.name.clone(),
        label: step_file.label.clone(),
        places: step_file.places,
        expected_days: step_file.expected_days,
        requires,
    })
}
