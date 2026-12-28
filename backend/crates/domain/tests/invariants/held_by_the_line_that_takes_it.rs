use std::collections::HashMap;

use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::computed::served_floor::floor_snapshot::FloorSnapshot;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::lines_taking_work_item::lines_taking_work_item;
use crate::readable_floor_configuration::readable_floor_configuration;
use crate::small_floor_configurations::{
    every_small_floor_configuration, sizes_of_many_restrictions,
};
use crate::small_work_items::{every_small_work_item, floor_snapshot_of, readable_work_item};

/// The work items carry no label of a place, so each is spilled beside the line that holds it.
#[test]
fn a_work_item_is_held_by_the_line_that_takes_it() {
    for largest_size in sizes_of_many_restrictions() {
        let work_items: Vec<WorkItem> =
            every_small_work_item(&largest_size.labels_deciding_the_line());
        check_on_accepted_floor_configurations(
            "held by the line that takes it",
            every_small_floor_configuration(&largest_size),
            |floor_configuration: &FloorConfiguration| {
                assert_held_by_the_lines_that_take_them(floor_configuration, &work_items);
                work_items.len()
            },
        );
    }
}

fn assert_held_by_the_lines_that_take_them(
    floor_configuration: &FloorConfiguration,
    work_items: &[WorkItem],
) {
    let floor_snapshot: FloorSnapshot = floor_snapshot_of(floor_configuration, work_items);
    let mut holding_line_keys: HashMap<i64, Vec<&str>> = HashMap::new();
    for line_floor in &floor_snapshot.line_floors {
        for spilled_work_item in &line_floor.spilled_work_items {
            holding_line_keys
                .entry(spilled_work_item.work_item_id)
                .or_default()
                .push(&line_floor.key);
        }
    }
    for work_item in work_items {
        let taking_line_keys: Vec<&str> = lines_taking_work_item(floor_configuration, work_item)
            .into_iter()
            .map(|line: &Line| line.key.as_str())
            .collect();
        let line_keys_holding_it: Vec<&str> =
            holding_line_keys.remove(&work_item.id).unwrap_or_default();
        assert_eq!(
            line_keys_holding_it,
            taking_line_keys,
            "the lines holding a work item (left) are not those that take it (right)\n{}\n{}",
            readable_floor_configuration(floor_configuration),
            readable_work_item(work_item)
        );
    }
}
