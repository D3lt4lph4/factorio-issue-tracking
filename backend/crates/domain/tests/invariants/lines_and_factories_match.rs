use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::floor_plan::factory_plan::FactoryPlan;
use factory_domain::computed::floor_plan::line_plan::LinePlan;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::readable_floor_plan::readable_floor_plan;
use crate::small_line_factory_configurations::every_small_line_factory_configuration;

#[test]
fn every_line_stands_in_a_factory_that_exists_and_every_factory_has_a_line() {
    check_on_accepted_floor_configurations(
        "lines and factories match",
        every_small_line_factory_configuration(),
        |floor_plan: &FloorPlan| {
            for line in &floor_plan.lines {
                assert_stands_in_a_factory(floor_plan, line);
            }
            for factory in &floor_plan.factories {
                assert_has_a_line(floor_plan, factory);
            }
            floor_plan.lines.len() + floor_plan.factories.len()
        },
    );
}

fn assert_stands_in_a_factory(floor_plan: &FloorPlan, line: &LinePlan) {
    assert!(
        floor_plan
            .factories
            .iter()
            .any(|factory: &FactoryPlan| factory.name == line.factory_name),
        "{} stands in no factory that exists\n{}",
        line.key,
        readable_floor_plan(floor_plan)
    );
}

fn assert_has_a_line(floor_plan: &FloorPlan, factory: &FactoryPlan) {
    assert!(
        floor_plan
            .lines
            .iter()
            .any(|line: &LinePlan| line.factory_name == factory.name),
        "the factory {:?} has no line\n{}",
        factory.name,
        readable_floor_plan(floor_plan)
    );
}
