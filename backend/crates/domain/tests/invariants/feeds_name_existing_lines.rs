use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::floor_plan::line_destination::LineDestination;
use factory_domain::computed::floor_plan::line_plan::LinePlan;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::small_feeding_configurations::{
    every_small_feeding_configuration, readable_feeding_configuration,
};

#[test]
fn a_line_that_feeds_another_names_one_that_exists() {
    check_on_accepted_floor_configurations(
        "feeds name existing lines",
        every_small_feeding_configuration().into_iter(),
        |floor_plan: &FloorPlan| {
            let fed_line_keys: Vec<&String> = floor_plan
                .lines
                .iter()
                .filter_map(|line: &LinePlan| match &line.destination {
                    LineDestination::Feeds { line_key } => Some(line_key),
                    LineDestination::EndsAt { .. } => None,
                })
                .collect();
            for fed_line_key in &fed_line_keys {
                assert_exists(floor_plan, fed_line_key);
            }
            fed_line_keys.len()
        },
    );
}

fn assert_exists(floor_plan: &FloorPlan, fed_line_key: &str) {
    assert!(
        floor_plan
            .lines
            .iter()
            .any(|line: &LinePlan| line.key == fed_line_key),
        "a line feeds {fed_line_key:?}, which does not exist\n{}",
        readable_feeding_configuration(floor_plan)
    );
}
