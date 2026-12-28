use crate::computed::floor_plan::exit_plan::ExitPlan;
use crate::computed::floor_plan::line_plan::LinePlan;
use crate::computed::floor_plan::parked_tank_plan::ParkedTankPlan;
use crate::computed::floor_plan::step_plan::StepPlan;
use crate::computed::floor_plan::storage_plan::StoragePlan;
use crate::label::Label;
use std::collections::HashMap;

use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::{Validated, sound_unless};

/// One use of a label by the line, for a step, an exit, the storage or a parked tank.
struct LabelUse<'a> {
    label: &'a Label,
    /// For the error message, for example "step `Review` of line `development`".
    description: String,
    /// The step, exit, storage or parked tank carrying the label.
    configuration_place: ConfigurationPlace,
}

/// Within a line, a label puts a work item in one place: a step, an exit, the storage or a parked tank.
pub fn validate_labels_of_line(line: &LinePlan) -> Validated<()> {
    let mut placed_faults: Vec<PlacedFault> = vec![];
    let mut last_label_uses: HashMap<&Label, LabelUse> = HashMap::new();
    for label_use in label_uses(line) {
        if let Some(earlier_use) = last_label_uses.get(label_use.label) {
            placed_faults.push(
                ConfigurationFault::DuplicateLabel {
                    label: label_use.label.clone(),
                    first_use: earlier_use.description.clone(),
                    second_use: label_use.description.clone(),
                }
                .at(label_use.configuration_place.clone().key("label")),
            );
        }
        last_label_uses.insert(label_use.label, label_use);
    }
    sound_unless(placed_faults)
}

/// Every use of a label by the line: its steps, then its exits, its storage and its parked tanks.
fn label_uses(line: &LinePlan) -> Vec<LabelUse<'_>> {
    [
        step_label_uses(line),
        exit_label_uses(line),
        storage_label_uses(line),
        parked_tank_label_uses(line),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn step_label_uses(line: &LinePlan) -> Vec<LabelUse<'_>> {
    line.steps
        .iter()
        .enumerate()
        .map(|(step_index, step): (usize, &StepPlan)| LabelUse {
            label: &step.label,
            description: format!("step `{}` of line `{}`", step.name, line.key),
            configuration_place: ConfigurationPlace::line(&line.key)
                .key("steps")
                .list_position(step_index),
        })
        .collect()
}

fn exit_label_uses(line: &LinePlan) -> Vec<LabelUse<'_>> {
    line.exits
        .iter()
        .enumerate()
        .map(|(exit_index, exit): (usize, &ExitPlan)| LabelUse {
            label: &exit.label,
            description: format!("exit `{}` of line `{}`", exit.name, line.key),
            configuration_place: ConfigurationPlace::line(&line.key)
                .key("exits")
                .list_position(exit_index),
        })
        .collect()
}

/// None for a line without a storage.
fn storage_label_uses(line: &LinePlan) -> Vec<LabelUse<'_>> {
    line.storage
        .iter()
        .map(|storage: &StoragePlan| LabelUse {
            label: &storage.label,
            description: format!("storage `{}` of line `{}`", storage.name, line.key),
            configuration_place: ConfigurationPlace::line(&line.key).key("storage"),
        })
        .collect()
}

fn parked_tank_label_uses(line: &LinePlan) -> Vec<LabelUse<'_>> {
    line.parked_tanks
        .iter()
        .enumerate()
        .map(
            |(parked_tank_index, parked_tank): (usize, &ParkedTankPlan)| LabelUse {
                label: &parked_tank.label,
                description: format!("parked tank `{}` of line `{}`", parked_tank.name, line.key),
                configuration_place: ConfigurationPlace::line(&line.key)
                    .key("parked_tanks")
                    .list_position(parked_tank_index),
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computed::checks_of_configuration::test_line::{LineBuilder, line};
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;
    use crate::computed::checks_of_configuration::validated::faults_of;

    #[test]
    fn a_line_with_distinct_labels_is_accepted() {
        let line: LinePlan = line("a")
            .with_step_label("a::one")
            .with_storage_label("a::backlog")
            .with_exit_label("a::out");
        assert!(validate_labels_of_line(&line).is_ok());
    }

    #[test]
    fn a_label_of_a_step_that_is_also_on_an_exit_is_refused_at_the_exit() {
        let line: LinePlan = line("a")
            .with_step_label("a::one")
            .with_exit_label("a::one");
        let placed_fault: PlacedFault = validate_labels_of_line(&line).only_placed_fault();
        assert_eq!(
            placed_fault.to_string(),
            "lines.a.exits[0].label: label `a::one` is used twice: by step `Step` of line `a` and by exit `Exit` of line `a`; a label puts a work item in one place of its line: give one of them another label"
        );
    }

    #[test]
    fn a_label_of_a_step_that_is_also_on_the_storage_is_refused_at_the_storage() {
        let line: LinePlan = line("a")
            .with_step_label("a::one")
            .with_storage_label("a::one");
        let placed_fault: PlacedFault = validate_labels_of_line(&line).only_placed_fault();
        assert_eq!(
            placed_fault.configuration_place.to_string(),
            "lines.a.storage.label"
        );
    }

    #[test]
    fn every_further_use_of_a_label_is_refused_in_the_order_of_the_line() {
        let line: LinePlan = line("a")
            .with_step_label("a::one")
            .with_step_label("a::one")
            .with_exit_label("a::one");
        let places: Vec<String> = faults_of(&validate_labels_of_line(&line))
            .iter()
            .map(|placed_fault: &PlacedFault| placed_fault.configuration_place.to_string())
            .collect();
        assert_eq!(places, ["lines.a.steps[1].label", "lines.a.exits[0].label"]);
    }
}
