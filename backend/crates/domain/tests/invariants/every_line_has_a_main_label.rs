use factory_domain::computed::floor_plan::FloorPlan;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::readable_floor_plan::readable_floor_plan;
use crate::small_main_label_configurations::every_small_main_label_configuration;

/// That a line has a main label at all is carried by its type; that it is not blank is not.
#[test]
fn every_line_has_a_main_label_which_is_not_blank() {
    check_on_accepted_floor_configurations(
        "every line has a main label",
        every_small_main_label_configuration(),
        |floor_plan: &FloorPlan| {
            for line in &floor_plan.lines {
                assert!(
                    line.main_label
                        .as_str()
                        .contains(|character: char| !character.is_whitespace()),
                    "the main label of {} is blank\n{}",
                    line.key,
                    readable_floor_plan(floor_plan)
                );
            }
            floor_plan.lines.len()
        },
    );
}
