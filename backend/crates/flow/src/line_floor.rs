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
        .map(|line_index| line_floor(positioned_floor, line_index))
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
        .filter(|positioned_work_item| {
            positioned_work_item.released_from_line_index == Some(line_index)
        })
        .count() as u32
}

fn spilled_work_items(positioned_floor: &PositionedFloor, line_index: usize) -> Vec<StrayWorkItem> {
    stray_work_items(
        positioned_floor
            .positioned_work_items
            .iter()
            .filter(|positioned_work_item| {
                positioned_work_item.spilled_from_line_index == Some(line_index)
            })
            .map(|positioned_work_item| &positioned_work_item.work_item_with_history)
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use crate::floor_snapshot::FloorSnapshot;
    use crate::line_floor::storage_floor::StorageFloor;
    use crate::test_fixtures::*;

    fn work_item_ids_at_first_station(
        floor_snapshot: &FloorSnapshot,
        line_index: usize,
    ) -> Vec<i64> {
        work_item_ids(&floor_snapshot.line_floors[line_index].station_floors[0].floor_work_items)
    }

    /// Work items 1 and 3 carry a label of the line `dev` without its category, 2 and 4 with it; 5 is on a line without a
    /// category.
    fn floor_of_work_items_with_or_without_category() -> FloorSnapshot {
        floor_snapshot_of(
            &floor_configuration_with_categories(),
            &synced_work_items(&[
                work_item(1).labelled(&["dev::doing"]),
                work_item(2).labelled(&["dev::doing", "cat::dev"]),
                work_item(3).labelled(&["dev::backlog"]),
                work_item(4).labelled(&["dev::backlog", "cat::dev"]),
                work_item(5).labelled(&["ops::doing"]),
            ]),
        )
    }

    #[test]
    fn a_line_with_a_category_holds_only_the_work_items_carrying_it() {
        let floor_snapshot: FloorSnapshot = floor_of_work_items_with_or_without_category();
        assert_eq!(work_item_ids_at_first_station(&floor_snapshot, 1), vec![2]);
        let storage_floor: Option<&StorageFloor> =
            floor_snapshot.line_floors[1].storage_floor.as_ref();
        let storage_floor: &StorageFloor = storage_floor.unwrap();
        assert_eq!(storage_floor.work_item_count, 1);
        assert_eq!(storage_floor.stored_work_items[0].work_item_id, 4);
    }

    #[test]
    fn a_line_without_a_category_holds_a_work_item_by_its_step_label_alone() {
        let floor_snapshot: FloorSnapshot = floor_of_work_items_with_or_without_category();
        assert_eq!(work_item_ids_at_first_station(&floor_snapshot, 2), vec![5]);
    }

    #[test]
    fn a_work_item_with_a_label_of_a_line_without_its_category_is_spilled_beside_it() {
        let floor_snapshot: FloorSnapshot = floor_of_work_items_with_or_without_category();
        assert_eq!(spilled_work_item_ids(&floor_snapshot, 1), vec![1, 3]);
        assert!(floor_snapshot.ore_patches.is_empty());
    }

    #[test]
    fn the_spilled_work_items_count_as_on_no_line() {
        let floor_snapshot: FloorSnapshot = floor_of_work_items_with_or_without_category();
        assert_eq!(floor_snapshot.open_work_item_count, 5);
        assert_eq!(floor_snapshot.off_floor_work_item_count, 2);
    }

    /// Work items carrying the category `cat::dev`, among them one on its line, one closed and one of two categories.
    fn floor_of_work_items_of_the_dev_category() -> FloorSnapshot {
        floor_snapshot_of(
            &floor_configuration_with_categories(),
            &synced_work_items(&[
                work_item(1)
                    .labelled(&["cat::dev", "dev::stale"])
                    .last_touched_on(december(10)),
                work_item(2)
                    .labelled(&["cat::dev"])
                    .last_touched_on(december(8)),
                // On the line: not spilled.
                work_item(3).labelled(&["cat::dev", "dev::doing"]),
                // Closed: never spilled.
                work_item(4).labelled(&["cat::dev"]).closed_on(december(8)),
                work_item(5).labelled(&["cat::dev", "cat::spec"]),
            ]),
        )
    }

    #[test]
    fn an_open_work_item_of_a_line_category_with_none_of_its_labels_is_spilled_beside_it() {
        let floor_snapshot: FloorSnapshot = floor_of_work_items_of_the_dev_category();
        // The longest untouched first.
        assert_eq!(spilled_work_item_ids(&floor_snapshot, 1), vec![2, 1]);
        assert!(floor_snapshot.ore_patches.is_empty());
        assert_eq!(floor_snapshot.off_floor_work_item_count, 3);
    }

    #[test]
    fn a_work_item_of_two_categories_is_spilled_beside_the_first_line_in_file_order() {
        let floor_snapshot: FloorSnapshot = floor_of_work_items_of_the_dev_category();
        assert_eq!(spilled_work_item_ids(&floor_snapshot, 0), vec![5]);
        assert!(spilled_work_item_ids(&floor_snapshot, 2).is_empty());
    }

    /// Work items of Haropa by e-mail, of Haropa and of nobody: at the shared step, in the storage, spilled and closed.
    fn floor_of_support_belts() -> FloorSnapshot {
        floor_snapshot_of(
            &support_belts_floor_configuration(),
            &synced_work_items(&[
                work_item(1).labelled(&["cat::support", "support::doing", "Haropa"]),
                work_item(2)
                    .labelled(&["cat::support", "support::doing", "Haropa"])
                    .created_by_email(),
                work_item(3).labelled(&["cat::support", "support::doing"]),
                work_item(4)
                    .labelled(&["cat::support", "support::new", "Haropa"])
                    .created_by_email(),
                work_item(5).labelled(&["cat::support", "support::new"]),
                work_item(6).labelled(&["cat::support", "Haropa"]),
                work_item(7)
                    .labelled(&["cat::support", "support::doing", "Haropa"])
                    .closed_on(december(8)),
            ]),
        )
    }

    #[test]
    fn each_belt_of_a_shared_process_works_only_on_the_work_items_it_takes() {
        let floor_snapshot: FloorSnapshot = floor_of_support_belts();
        assert_eq!(work_item_ids_at_first_station(&floor_snapshot, 0), vec![2]);
        assert_eq!(work_item_ids_at_first_station(&floor_snapshot, 1), vec![1]);
        assert_eq!(work_item_ids_at_first_station(&floor_snapshot, 2), vec![3]);
    }

    #[test]
    fn each_belt_of_a_shared_process_stores_only_the_work_items_it_takes() {
        let floor_snapshot: FloorSnapshot = floor_of_support_belts();
        let stored_work_item_counts: Vec<u32> = floor_snapshot
            .line_floors
            .iter()
            .map(|line_floor| line_floor.storage_floor.as_ref().unwrap().work_item_count)
            .collect();
        assert_eq!(stored_work_item_counts, vec![1, 0, 1]);
    }

    #[test]
    fn a_work_item_is_spilled_beside_the_only_belt_that_takes_it() {
        let floor_snapshot: FloorSnapshot = floor_of_support_belts();
        assert!(spilled_work_item_ids(&floor_snapshot, 0).is_empty());
        assert_eq!(spilled_work_item_ids(&floor_snapshot, 1), vec![6]);
        assert!(spilled_work_item_ids(&floor_snapshot, 2).is_empty());
    }

    #[test]
    fn a_closed_work_item_is_in_the_silo_of_the_belt_that_takes_it() {
        let closed_work_item_counts: Vec<u32> = floor_of_support_belts()
            .line_floors
            .iter()
            .map(|line_floor| line_floor.silo.closed_work_item_count)
            .collect();
        assert_eq!(closed_work_item_counts, vec![0, 1, 0]);
    }
}
