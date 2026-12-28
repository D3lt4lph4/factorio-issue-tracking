use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::line_plan::Line;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::lines_taking_work_item::lines_taking_work_item;
use crate::readable_floor_configuration::readable_floor_configuration;
use crate::small_floor_configurations::{
    every_small_floor_configuration, sizes_of_many_restrictions,
};
use crate::small_work_items::{every_small_work_item, readable_work_item};

#[test]
fn a_work_item_is_held_by_at_most_one_line() {
    for largest_size in sizes_of_many_restrictions() {
        let work_items: Vec<WorkItem> =
            every_small_work_item(&largest_size.labels_deciding_the_line());
        check_on_accepted_floor_configurations(
            "at most one line",
            every_small_floor_configuration(&largest_size),
            |floor_configuration: &FloorConfiguration| {
                for work_item in &work_items {
                    assert_at_most_one_line(floor_configuration, work_item);
                }
                work_items.len()
            },
        );
    }
}

fn assert_at_most_one_line(floor_configuration: &FloorConfiguration, work_item: &WorkItem) {
    let taking_lines: Vec<&Line> = lines_taking_work_item(floor_configuration, work_item);
    assert!(
        taking_lines.len() <= 1,
        "{} lines take the same work item: {}\n{}\n{}",
        taking_lines.len(),
        taking_lines
            .iter()
            .map(|line: &&Line| line.key.as_str())
            .collect::<Vec<&str>>()
            .join(", "),
        readable_floor_configuration(floor_configuration),
        readable_work_item(work_item)
    );
}
