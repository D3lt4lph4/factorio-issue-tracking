use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::line_plan::Line;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::small_feeding_configurations::{
    every_small_feeding_configuration, fed_line, readable_feeding_configuration,
};

#[test]
fn following_feeds_from_line_to_line_never_loops() {
    check_on_accepted_floor_configurations(
        "feeds never loops",
        every_small_feeding_configuration().into_iter(),
        |floor_configuration: &FloorConfiguration| {
            for line in &floor_configuration.lines {
                assert_reaches_an_end(floor_configuration, line);
            }
            floor_configuration.lines.len()
        },
    );
}

/// A way without a loop passes each line once at most, so it has ended after as many moves as there are lines.
fn assert_reaches_an_end(floor_configuration: &FloorConfiguration, start_line: &Line) {
    let mut reached_line: Option<&Line> = Some(start_line);
    for _ in &floor_configuration.lines {
        reached_line = reached_line.and_then(|line: &Line| fed_line(floor_configuration, line));
    }
    assert!(
        reached_line.is_none(),
        "following feeds from {} never ends\n{}",
        start_line.key,
        readable_feeding_configuration(floor_configuration)
    );
}
