use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::floor_plan::factory_plan::FactoryPlan;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::readable_floor_plan::readable_floor_plan;
use crate::small_ore_configurations::every_small_ore_configuration;

#[test]
fn the_ore_lies_in_a_factory_that_exists() {
    check_on_accepted_floor_configurations(
        "the ore lies in an existing factory",
        every_small_ore_configuration(),
        |floor_plan: &FloorPlan| {
            let Some(ore_factory_name): Option<&String> = floor_plan.ore_factory_name.as_ref()
            else {
                return 0;
            };
            assert_exists(floor_plan, ore_factory_name);
            1
        },
    );
}

fn assert_exists(floor_plan: &FloorPlan, ore_factory_name: &str) {
    assert!(
        floor_plan
            .factories
            .iter()
            .any(|factory: &FactoryPlan| factory.name == ore_factory_name),
        "the ore lies in the factory {ore_factory_name:?}, which does not exist\n{}",
        readable_floor_plan(floor_plan)
    );
}
