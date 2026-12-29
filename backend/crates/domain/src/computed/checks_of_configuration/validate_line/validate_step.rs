use crate::computed::floor_plan::step_plan::StepPlan;

use crate::aggregates::floor_configuration::step::Step;
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validate_line::named_label::NamedLabel;
use crate::computed::checks_of_configuration::validated::{Validated, sound_unless};

/// A step needs a name, a label, at least one place and a positive number of expected days.
pub fn validate_step(line_key: &str, step_index: usize, step: &Step) -> Validated<StepPlan> {
    let step_place: ConfigurationPlace = ConfigurationPlace::line(line_key)
        .key("steps")
        .list_position(step_index);
    let named_label: NamedLabel = NamedLabel {
        line_key,
        line_part: "step",
        list_position: step_index,
        name: &step.name,
        label: &step.label,
        configuration_place: step_place.clone(),
    };
    sound_unless(
        [
            named_label.faults(),
            place_count_below_one(line_key, &step_place, step),
            expected_days_not_positive(line_key, &step_place, step),
        ]
        .concat(),
    )?;
    Ok(StepPlan {
        name: step.name.clone(),
        label: step.label.clone(),
        place_count: step.place_count,
        expected_days: step.expected_days,
        requires: step.requires.clone(),
    })
}

fn place_count_below_one(
    line_key: &str,
    step_place: &ConfigurationPlace,
    step: &Step,
) -> Vec<PlacedFault> {
    if step.place_count >= 1 {
        return vec![];
    }
    vec![
        ConfigurationFault::PlaceCountBelowOne {
            line_key: line_key.to_string(),
            step_name: step.name.clone(),
            place_count: step.place_count,
        }
        .at(step_place.clone().key("place_count")),
    ]
}

fn expected_days_not_positive(
    line_key: &str,
    step_place: &ConfigurationPlace,
    step: &Step,
) -> Vec<PlacedFault> {
    // False for NaN, which is therefore refused too.
    if step.expected_days > 0.0 {
        return vec![];
    }
    vec![
        ConfigurationFault::ExpectedDaysNotPositive {
            line_key: line_key.to_string(),
            step_name: step.name.clone(),
            expected_days: step.expected_days,
        }
        .at(step_place.clone().key("expected_days")),
    ]
}
