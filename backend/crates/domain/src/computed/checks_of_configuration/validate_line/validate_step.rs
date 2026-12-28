use crate::aggregates::floor_configuration::step_requirement::StepRequirement;
use crate::computed::floor_plan::step_plan::StepPlan;
use crate::label::Label;

use crate::aggregates::floor_configuration::written_floor_configuration::WrittenStep;
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validate_line::named_label::NamedLabel;
use crate::computed::checks_of_configuration::validated::{
    Validated, all_sound, faults_of, sound_unless,
};

/// A step needs a name, a label, at least one place, a positive number of expected days, and known requirements.
pub fn validate_step(
    line_key: &str,
    step_index: usize,
    written_step: &WrittenStep,
) -> Validated<StepPlan> {
    let step_place: ConfigurationPlace = ConfigurationPlace::line(line_key)
        .key("steps")
        .list_position(step_index);
    let label: Label = Label::from(written_step.label.as_str());
    let named_label: NamedLabel = NamedLabel {
        line_key,
        line_part: "step",
        list_position: step_index,
        name: &written_step.name,
        label: &label,
        configuration_place: step_place.clone(),
    };
    let requires: Validated<Vec<StepRequirement>> =
        validated_requirements(line_key, &step_place, written_step);
    sound_unless(
        [
            named_label.faults(),
            place_count_below_one(line_key, &step_place, written_step),
            expected_days_not_positive(line_key, &step_place, written_step),
            faults_of(&requires),
        ]
        .concat(),
    )?;
    Ok(StepPlan {
        name: written_step.name.clone(),
        label,
        place_count: written_step.place_count,
        expected_days: written_step.expected_days,
        requires: requires?,
    })
}

fn place_count_below_one(
    line_key: &str,
    step_place: &ConfigurationPlace,
    written_step: &WrittenStep,
) -> Vec<PlacedFault> {
    if written_step.place_count >= 1 {
        return vec![];
    }
    vec![
        ConfigurationFault::PlaceCountBelowOne {
            line_key: line_key.to_string(),
            step_name: written_step.name.clone(),
            place_count: written_step.place_count,
        }
        .at(step_place.clone().key("place_count")),
    ]
}

fn expected_days_not_positive(
    line_key: &str,
    step_place: &ConfigurationPlace,
    written_step: &WrittenStep,
) -> Vec<PlacedFault> {
    // False for NaN, which is therefore refused too.
    if written_step.expected_days > 0.0 {
        return vec![];
    }
    vec![
        ConfigurationFault::ExpectedDaysNotPositive {
            line_key: line_key.to_string(),
            step_name: written_step.name.clone(),
            expected_days: written_step.expected_days,
        }
        .at(step_place.clone().key("expected_days")),
    ]
}

/// Each unknown requirement is refused at its own place in the list.
fn validated_requirements(
    line_key: &str,
    step_place: &ConfigurationPlace,
    written_step: &WrittenStep,
) -> Validated<Vec<StepRequirement>> {
    all_sound(written_step.requires.iter().enumerate().map(
        |(requirement_index, requirement): (usize, &String)| {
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
    ))
}
