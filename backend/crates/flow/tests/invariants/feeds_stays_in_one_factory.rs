use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::line_plan::Line;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::small_feeding_configurations::{
    every_small_feeding_configuration, fed_line, readable_feeding_configuration,
};

#[test]
fn a_line_feeds_only_a_line_of_its_own_factory() {
    check_on_accepted_floor_configurations(
        "feeds stays in one factory",
        every_small_feeding_configuration().into_iter(),
        |floor_configuration: &FloorConfiguration| {
            for line in &floor_configuration.lines {
                assert_feeds_its_own_factory(floor_configuration, line);
            }
            floor_configuration.lines.len()
        },
    );
}

fn assert_feeds_its_own_factory(floor_configuration: &FloorConfiguration, line: &Line) {
    let fed_line: Option<&Line> = fed_line(floor_configuration, line);
    assert!(
        fed_line.is_none_or(|fed_line: &Line| fed_line.factory_name == line.factory_name),
        "{} feeds a line of another factory\n{}",
        line.key,
        readable_feeding_configuration(floor_configuration)
    );
}
