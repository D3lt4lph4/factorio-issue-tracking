use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::factory_plan::Factory;
use factory_domain::computed::floor_plan::line_plan::Line;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::readable_floor_configuration::readable_floor_configuration;
use crate::small_line_factory_configurations::every_small_line_factory_configuration;

#[test]
fn every_line_stands_in_a_factory_that_exists_and_every_factory_has_a_line() {
    check_on_accepted_floor_configurations(
        "lines and factories match",
        every_small_line_factory_configuration(),
        |floor_configuration: &FloorConfiguration| {
            for line in &floor_configuration.lines {
                assert_stands_in_a_factory(floor_configuration, line);
            }
            for factory in &floor_configuration.factories {
                assert_has_a_line(floor_configuration, factory);
            }
            floor_configuration.lines.len() + floor_configuration.factories.len()
        },
    );
}

fn assert_stands_in_a_factory(floor_configuration: &FloorConfiguration, line: &Line) {
    assert!(
        floor_configuration
            .factories
            .iter()
            .any(|factory: &Factory| factory.name == line.factory_name),
        "{} stands in no factory that exists\n{}",
        line.key,
        readable_floor_configuration(floor_configuration)
    );
}

fn assert_has_a_line(floor_configuration: &FloorConfiguration, factory: &Factory) {
    assert!(
        floor_configuration
            .lines
            .iter()
            .any(|line: &Line| line.factory_name == factory.name),
        "the factory {:?} has no line\n{}",
        factory.name,
        readable_floor_configuration(floor_configuration)
    );
}
