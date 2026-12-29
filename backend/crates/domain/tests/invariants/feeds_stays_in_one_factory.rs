use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::floor_plan::line_plan::LinePlan;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::small_feeding_configurations::{
    every_small_feeding_configuration, fed_line, readable_feeding_configuration,
};

#[test]
fn a_line_feeds_only_a_line_of_its_own_factory() {
    check_on_accepted_floor_configurations(
        "feeds stays in one factory",
        every_small_feeding_configuration().into_iter(),
        |floor_plan: &FloorPlan| {
            for line in &floor_plan.lines {
                assert_feeds_its_own_factory(floor_plan, line);
            }
            floor_plan.lines.len()
        },
    );
}

fn assert_feeds_its_own_factory(floor_plan: &FloorPlan, line: &LinePlan) {
    let fed_line: Option<&LinePlan> = fed_line(floor_plan, line);
    assert!(
        fed_line.is_none_or(|fed_line: &LinePlan| fed_line.factory_name == line.factory_name),
        "{} feeds a line of another factory\n{}",
        line.key,
        readable_feeding_configuration(floor_plan)
    );
}
