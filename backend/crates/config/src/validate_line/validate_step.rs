use factory_domain::label::Label;
use factory_domain::step::{Step, StepRequirement};

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::placed_fault::PlacedFault;
use crate::validate_line::named_label::NamedLabel;
use crate::validated::{Validated, all_sound, faults_of, sound_unless};
use crate::written_floor_configuration::WrittenStep;

/// A step needs a name, a label, at least one place, a positive number of expected days, and known requirements.
pub fn validate_step(
    line_key: &str,
    step_index: usize,
    written_step: &WrittenStep,
) -> Validated<Step> {
    let step_place: ConfigurationPlace = ConfigurationPlace::line(line_key)
        .key("steps")
        .list_position(step_index);
    let label: Label = Label::from(written_step.label.as_str());
    let mut placed_faults: Vec<PlacedFault> = NamedLabel {
        line_key,
        line_part: "step",
        list_position: step_index,
        name: &written_step.name,
        label: &label,
        configuration_place: step_place.clone(),
    }
    .faults();
    if written_step.places < 1 {
        placed_faults.push(
            ConfigurationFault::PlacesBelowOne {
                line_key: line_key.to_string(),
                step_name: written_step.name.clone(),
                places: written_step.places,
            }
            .at(step_place.clone().key("places")),
        );
    }
    // Not `<= 0.0`: NaN must be rejected too.
    if written_step.expected_days.is_nan() || written_step.expected_days <= 0.0 {
        placed_faults.push(
            ConfigurationFault::ExpectedDaysNotPositive {
                line_key: line_key.to_string(),
                step_name: written_step.name.clone(),
                expected_days: written_step.expected_days,
            }
            .at(step_place.clone().key("expected_days")),
        );
    }
    let requires: Validated<Vec<StepRequirement>> =
        all_sound(written_step.requires.iter().enumerate().map(
            |(requirement_index, requirement)| {
                StepRequirement::from_config_name(requirement).ok_or_else(|| {
                    let requires_place: ConfigurationPlace = step_place.clone().key("requires");
                    vec![
                        ConfigurationFault::UnknownRequirement {
                            line_key: line_key.to_string(),
                            step_name: written_step.name.clone(),
                            requirement: requirement.clone(),
                        }
                        .at(requires_place.list_position(requirement_index)),
                    ]
                })
            },
        ));
    placed_faults.extend(faults_of(&requires));
    sound_unless(placed_faults)?;
    Ok(Step {
        name: written_step.name.clone(),
        label,
        places: written_step.places,
        expected_days: written_step.expected_days,
        requires: requires?,
    })
}
