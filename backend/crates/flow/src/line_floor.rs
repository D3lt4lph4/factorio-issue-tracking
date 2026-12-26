//! A line on the floor: its stations and everything that stands beside them.

pub mod exit_count;
pub mod floor_work_item;
pub mod parked_tank_floor;
pub mod silo;
pub mod station_floor;
pub mod station_load;
pub mod station_state;
pub mod storage_floor;
pub mod work_item_age;
pub mod work_item_at_step;
pub mod work_item_deadline_status;
pub mod work_item_place;
pub mod work_item_priority;
pub mod work_item_warnings;

use crate::positioned_work_item::PositionedWorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::line_floor::exit_count::{ExitCount, exit_counts};
use crate::line_floor::parked_tank_floor::{ParkedFloor, parked_tank_floors};
use crate::line_floor::silo::{Silo, silo};
use crate::line_floor::station_floor::{StationFloor, station_floors};
use crate::line_floor::storage_floor::{StorageFloor, storage_floor};
use crate::positioned_floor::PositionedFloor;
use crate::stray_work_item::{StrayWorkItem, stray_work_items};

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct LineFloor {
    pub key: String,
    /// One per step, in order.
    pub station_floors: Vec<StationFloor>,
    /// One per exit, in order.
    pub exit_counts: Vec<ExitCount>,
    /// Work items released at the end of this line; always 0 for a line that feeds another.
    pub released_work_item_count: u32,
    /// The rockets of this line, one per iteration, carrying the work items closed after a last step on this line.
    pub silo: Silo,
    /// Open work items that fell off this line (its category and none of its labels, or one of its labels without its
    /// category), the longest untouched first.
    pub spilled_work_items: Vec<StrayWorkItem>,
    /// One per parked tank of this line, in order.
    pub parked_tank_floors: Vec<ParkedFloor>,
    /// Items not started, before the first station; `None` when the line has no storage.
    pub storage_floor: Option<StorageFloor>,
}

/// The lines on the floor, in the order of the configuration.
pub fn line_floors(positioned_floor: &PositionedFloor) -> Vec<LineFloor> {
    (0..positioned_floor.floor_configuration.lines.len())
        .map(|line_index: usize| line_floor(positioned_floor, line_index))
        .collect()
}

fn line_floor(positioned_floor: &PositionedFloor, line_index: usize) -> LineFloor {
    LineFloor {
        key: positioned_floor.floor_configuration.lines[line_index]
            .key
            .clone(),
        station_floors: station_floors(positioned_floor, line_index),
        exit_counts: exit_counts(positioned_floor, line_index),
        released_work_item_count: released_work_item_count(positioned_floor, line_index),
        silo: silo(positioned_floor, line_index),
        spilled_work_items: spilled_work_items(positioned_floor, line_index),
        parked_tank_floors: parked_tank_floors(positioned_floor, line_index),
        storage_floor: storage_floor(positioned_floor, line_index),
    }
}

fn released_work_item_count(positioned_floor: &PositionedFloor, line_index: usize) -> u32 {
    positioned_floor
        .positioned_work_items
        .iter()
        .filter(|positioned_work_item: &&PositionedWorkItem<'_>| {
            positioned_work_item.released_from_line_index == Some(line_index)
        })
        .count() as u32
}

fn spilled_work_items(positioned_floor: &PositionedFloor, line_index: usize) -> Vec<StrayWorkItem> {
    stray_work_items(
        positioned_floor
            .positioned_work_items
            .iter()
            .filter(|positioned_work_item: &&PositionedWorkItem<'_>| {
                positioned_work_item.spilled_from_line_index == Some(line_index)
            })
            .map(|positioned_work_item: &PositionedWorkItem<'_>| {
                &positioned_work_item.work_item_with_history
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use crate::floor_snapshot::FloorSnapshot;
    use crate::line_floor::LineFloor;
    use crate::line_floor::storage_floor::StorageFloor;
    use crate::test_fixtures::*;

    const DOING_WITHOUT_CATEGORY_ID: i64 = 1;
    const DOING_ID: i64 = 2;
    const STORED_WITHOUT_CATEGORY_ID: i64 = 3;
    const STORED_ID: i64 = 4;
    const ON_LINE_WITHOUT_CATEGORY_ID: i64 = 5;

    /// Work items carrying a label of the line `dev` with its category or without, and one on `ops`, which has no category.
    fn floor_of_work_items_with_or_without_category() -> FloorSnapshot {
        floor_snapshot_of(
            &floor_configuration_with_categories(),
            &synced_work_items(&[
                work_item(DOING_WITHOUT_CATEGORY_ID).labelled(&["dev::doing"]),
                work_item(DOING_ID).labelled(&["dev::doing", "cat::dev"]),
                work_item(STORED_WITHOUT_CATEGORY_ID).labelled(&["dev::backlog"]),
                work_item(STORED_ID).labelled(&["dev::backlog", "cat::dev"]),
                work_item(ON_LINE_WITHOUT_CATEGORY_ID).labelled(&["ops::doing"]),
            ]),
        )
    }

    #[test]
    fn the_stations_of_a_line_with_a_category_hold_only_the_work_items_carrying_it() {
        let floor_snapshot: FloorSnapshot = floor_of_work_items_with_or_without_category();
        assert_eq!(
            work_item_ids(&station_of_step(&floor_snapshot, "dev::doing").floor_work_items),
            vec![DOING_ID]
        );
    }

    #[test]
    fn the_storage_of_a_line_with_a_category_holds_only_the_work_items_carrying_it() {
        let floor_snapshot: FloorSnapshot = floor_of_work_items_with_or_without_category();
        let dev_line_floor: &LineFloor = line_floor_of(&floor_snapshot, "dev");
        let storage_floor: &StorageFloor = dev_line_floor.storage_floor.as_ref().unwrap();
        assert_eq!(storage_floor.work_item_count, 1);
        assert_eq!(
            work_item_ids(&storage_floor.stored_work_items),
            vec![STORED_ID]
        );
    }

    #[test]
    fn a_line_without_a_category_holds_a_work_item_by_its_step_label_alone() {
        let floor_snapshot: FloorSnapshot = floor_of_work_items_with_or_without_category();
        assert_eq!(
            work_item_ids(&station_of_step(&floor_snapshot, "ops::doing").floor_work_items),
            vec![ON_LINE_WITHOUT_CATEGORY_ID]
        );
    }

    #[test]
    fn a_work_item_with_a_label_of_a_line_without_its_category_is_spilled_beside_it() {
        assert_eq!(
            spilled_work_item_ids(&floor_of_work_items_with_or_without_category(), "dev"),
            vec![DOING_WITHOUT_CATEGORY_ID, STORED_WITHOUT_CATEGORY_ID]
        );
    }

    #[test]
    fn the_spilled_work_items_are_in_no_ore_patch() {
        assert!(
            floor_of_work_items_with_or_without_category()
                .ore_patches
                .is_empty()
        );
    }

    #[test]
    fn the_spilled_work_items_count_as_on_no_line() {
        assert_eq!(
            floor_of_work_items_with_or_without_category().off_floor_work_item_count,
            2
        );
    }

    const OF_DEV_TOUCHED_LAST_ID: i64 = 1;
    const OF_DEV_LONGEST_UNTOUCHED_ID: i64 = 2;
    const OF_DEV_AT_STEP_ID: i64 = 3;
    const OF_DEV_CLOSED_ID: i64 = 4;
    const OF_DEV_AND_SPEC_ID: i64 = 5;

    /// Work items carrying the category `cat::dev`, among them one on its line, one closed and one of two categories.
    fn floor_of_work_items_of_the_dev_category() -> FloorSnapshot {
        floor_snapshot_of(
            &floor_configuration_with_categories(),
            &synced_work_items(&[
                work_item(OF_DEV_TOUCHED_LAST_ID)
                    .labelled(&["cat::dev", "unrelated"])
                    .last_touched_on(december(10)),
                work_item(OF_DEV_LONGEST_UNTOUCHED_ID)
                    .labelled(&["cat::dev"])
                    .last_touched_on(december(8)),
                work_item(OF_DEV_AT_STEP_ID).labelled(&["cat::dev", "dev::doing"]),
                work_item(OF_DEV_CLOSED_ID)
                    .labelled(&["cat::dev"])
                    .closed_on(december(8)),
                work_item(OF_DEV_AND_SPEC_ID).labelled(&["cat::dev", "cat::spec"]),
            ]),
        )
    }

    #[test]
    fn an_open_work_item_of_a_line_category_with_none_of_its_labels_is_spilled_beside_it() {
        assert_eq!(
            spilled_work_item_ids(&floor_of_work_items_of_the_dev_category(), "dev"),
            vec![OF_DEV_LONGEST_UNTOUCHED_ID, OF_DEV_TOUCHED_LAST_ID]
        );
    }

    #[test]
    fn a_work_item_of_two_categories_is_spilled_beside_the_first_line_in_file_order() {
        assert_eq!(
            spilled_work_item_ids(&floor_of_work_items_of_the_dev_category(), "spec"),
            vec![OF_DEV_AND_SPEC_ID]
        );
    }

    #[test]
    fn nothing_is_spilled_beside_a_line_without_a_category() {
        assert!(
            spilled_work_item_ids(&floor_of_work_items_of_the_dev_category(), "ops").is_empty()
        );
    }

    const DOING_OF_HAROPA_ID: i64 = 1;
    const DOING_OF_HAROPA_BY_EMAIL_ID: i64 = 2;
    const DOING_OF_NOBODY_ID: i64 = 3;
    const STORED_OF_HAROPA_BY_EMAIL_ID: i64 = 4;
    const STORED_OF_NOBODY_ID: i64 = 5;
    const SPILLED_OF_HAROPA_ID: i64 = 6;
    const CLOSED_OF_HAROPA_ID: i64 = 7;

    fn floor_of_support_belts() -> FloorSnapshot {
        floor_snapshot_of(
            &support_belts_floor_configuration(),
            &synced_work_items(&[
                work_item(DOING_OF_HAROPA_ID).labelled(&[
                    "cat::support",
                    "support::doing",
                    "Haropa",
                ]),
                work_item(DOING_OF_HAROPA_BY_EMAIL_ID)
                    .labelled(&["cat::support", "support::doing", "Haropa"])
                    .created_by_email(),
                work_item(DOING_OF_NOBODY_ID).labelled(&["cat::support", "support::doing"]),
                work_item(STORED_OF_HAROPA_BY_EMAIL_ID)
                    .labelled(&["cat::support", "support::new", "Haropa"])
                    .created_by_email(),
                work_item(STORED_OF_NOBODY_ID).labelled(&["cat::support", "support::new"]),
                work_item(SPILLED_OF_HAROPA_ID).labelled(&["cat::support", "Haropa"]),
                work_item(CLOSED_OF_HAROPA_ID)
                    .labelled(&["cat::support", "support::doing", "Haropa"])
                    .closed_on(december(8)),
            ]),
        )
    }

    #[test]
    fn each_belt_of_a_shared_process_works_only_on_the_work_items_it_takes() {
        let floor_snapshot: FloorSnapshot = floor_of_support_belts();
        let ids_at_station_of = |line_key: &str| -> Vec<i64> {
            let line_floor: &LineFloor = line_floor_of(&floor_snapshot, line_key);
            work_item_ids(&station_at(line_floor, "support::doing").floor_work_items)
        };
        assert_eq!(
            ids_at_station_of("haropa-email"),
            vec![DOING_OF_HAROPA_BY_EMAIL_ID]
        );
        assert_eq!(ids_at_station_of("haropa"), vec![DOING_OF_HAROPA_ID]);
        assert_eq!(ids_at_station_of("support"), vec![DOING_OF_NOBODY_ID]);
    }

    #[test]
    fn each_belt_of_a_shared_process_stores_only_the_work_items_it_takes() {
        let floor_snapshot: FloorSnapshot = floor_of_support_belts();
        let stored_ids_of = |line_key: &str| -> Vec<i64> {
            let line_floor: &LineFloor = line_floor_of(&floor_snapshot, line_key);
            work_item_ids(&line_floor.storage_floor.as_ref().unwrap().stored_work_items)
        };
        assert_eq!(
            stored_ids_of("haropa-email"),
            vec![STORED_OF_HAROPA_BY_EMAIL_ID]
        );
        assert!(stored_ids_of("haropa").is_empty());
        assert_eq!(stored_ids_of("support"), vec![STORED_OF_NOBODY_ID]);
    }

    #[test]
    fn a_work_item_is_spilled_beside_the_only_belt_that_takes_it() {
        let floor_snapshot: FloorSnapshot = floor_of_support_belts();
        assert!(spilled_work_item_ids(&floor_snapshot, "haropa-email").is_empty());
        assert_eq!(
            spilled_work_item_ids(&floor_snapshot, "haropa"),
            vec![SPILLED_OF_HAROPA_ID]
        );
        assert!(spilled_work_item_ids(&floor_snapshot, "support").is_empty());
    }

    #[test]
    fn a_closed_work_item_is_in_the_silo_of_the_belt_that_takes_it() {
        let floor_snapshot: FloorSnapshot = floor_of_support_belts();
        let closed_count_of = |line_key: &str| -> u32 {
            line_floor_of(&floor_snapshot, line_key)
                .silo
                .closed_work_item_count
        };
        assert_eq!(closed_count_of("haropa-email"), 0);
        assert_eq!(closed_count_of("haropa"), 1);
        assert_eq!(closed_count_of("support"), 0);
    }
}
