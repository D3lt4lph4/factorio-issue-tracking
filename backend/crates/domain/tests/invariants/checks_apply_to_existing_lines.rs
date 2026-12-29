use factory_domain::aggregates::floor_configuration::check::{ALL_LINES, Check};
use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::floor_plan::line_plan::LinePlan;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::readable_floor_plan::readable_floor_plan;
use crate::small_check_configurations::every_small_check_configuration;

#[test]
fn a_check_applies_to_all_lines_or_to_one_that_exists() {
    check_on_accepted_floor_configurations(
        "checks apply to existing lines",
        every_small_check_configuration(),
        |floor_plan: &FloorPlan| {
            for check in &floor_plan.checks {
                assert_applies_to_existing_lines(floor_plan, check);
            }
            floor_plan.checks.len()
        },
    );
}

/// All lines or one, never both: a check for the one line keyed `all` could not be told from a check for all of them.
fn assert_applies_to_existing_lines(floor_plan: &FloorPlan, check: &Check) {
    let applies_to_all_lines: bool = check.applies_to == ALL_LINES;
    let applies_to_one_line: bool = floor_plan
        .lines
        .iter()
        .any(|line: &LinePlan| line.key == check.applies_to);
    assert!(
        applies_to_all_lines != applies_to_one_line,
        "a check applies to {:?}: all lines {applies_to_all_lines}, one that exists {applies_to_one_line}\n{}",
        check.applies_to,
        readable_floor_plan(floor_plan)
    );
}
