use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::floor_plan::exit_plan::ExitPlan;
use factory_domain::computed::floor_plan::line_plan::LinePlan;
use factory_domain::computed::floor_plan::parked_tank_plan::ParkedTankPlan;
use factory_domain::computed::floor_plan::step_plan::StepPlan;
use factory_domain::computed::floor_plan::storage_plan::StoragePlan;
use factory_domain::label::Label;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::readable_floor_configuration::readable_floor_configuration;
use crate::small_label_use_configurations::every_small_label_use_configuration;

#[test]
fn within_a_line_a_label_belongs_to_one_place_only() {
    check_on_accepted_floor_configurations(
        "one place per label in a line",
        every_small_label_use_configuration(),
        |floor_configuration: &FloorPlan| {
            for line in &floor_configuration.lines {
                assert_one_place_per_label(floor_configuration, line);
            }
            floor_configuration.lines.len()
        },
    );
}

fn assert_one_place_per_label(floor_configuration: &FloorPlan, line: &LinePlan) {
    let place_labels: Vec<&Label> = place_labels(line);
    for place_label in &place_labels {
        let place_count: usize = place_labels
            .iter()
            .filter(|other_place_label: &&&Label| *other_place_label == place_label)
            .count();
        assert_eq!(
            place_count,
            1,
            "{place_label} belongs to {place_count} places of {}\n{}",
            line.key,
            readable_floor_configuration(floor_configuration)
        );
    }
}

/// The label of each step, exit, storage and parked tank, as many times as it is given.
fn place_labels(line: &LinePlan) -> Vec<&Label> {
    let mut place_labels: Vec<&Label> = vec![];
    place_labels.extend(line.steps.iter().map(|step: &StepPlan| &step.label));
    place_labels.extend(line.exits.iter().map(|exit: &ExitPlan| &exit.label));
    place_labels.extend(
        line.storage
            .iter()
            .map(|storage: &StoragePlan| &storage.label),
    );
    place_labels.extend(
        line.parked_tanks
            .iter()
            .map(|parked_tank: &ParkedTankPlan| &parked_tank.label),
    );
    place_labels
}
