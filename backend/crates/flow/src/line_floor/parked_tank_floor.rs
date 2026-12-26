//! The parked tanks of a line with the open work items set aside in each.

use factory_domain::label::Label;
use serde::Serialize;
use ts_rs::TS;

use crate::positioned_floor::PositionedFloor;
use crate::stray_work_item::{StrayWorkItem, stray_work_items};
use crate::work_item_position::WorkItemPosition;

/// A parked tank of a line and the open work items set aside in it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ParkedFloor {
    pub name: String,
    pub label: Label,
    /// The longest untouched first.
    pub stray_work_items: Vec<StrayWorkItem>,
}

/// One per parked tank of the line, in the order of the configuration.
pub fn parked_tank_floors(
    positioned_floor: &PositionedFloor,
    line_index: usize,
) -> Vec<ParkedFloor> {
    positioned_floor.floor_configuration.lines[line_index]
        .parked
        .iter()
        .enumerate()
        .map(|(parked_tank_index, parked_tank)| {
            let work_item_position_in_tank: WorkItemPosition = WorkItemPosition::Parked {
                line_index,
                parked_tank_index,
            };
            ParkedFloor {
                name: parked_tank.name.clone(),
                label: parked_tank.label.clone(),
                stray_work_items: stray_work_items(
                    positioned_floor
                        .positioned_work_items
                        .iter()
                        .filter(|positioned_work_item| {
                            positioned_work_item.open_work_item_position()
                                == Some(work_item_position_in_tank)
                        })
                        .map(|positioned_work_item| &positioned_work_item.work_item_with_history)
                        .collect(),
                ),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::floor_snapshot::FloorSnapshot;
    use crate::line_floor::LineFloor;
    use crate::line_floor::parked_tank_floor::ParkedFloor;
    use crate::test_fixtures::*;
    use factory_domain::label::Label;

    /// The ids in each parked tank of the line, in order.
    fn parked_work_item_ids(floor_snapshot: &FloorSnapshot, line_index: usize) -> Vec<Vec<i64>> {
        floor_snapshot.line_floors[line_index]
            .parked_tank_floors
            .iter()
            .map(|parked_floor| work_item_ids(&parked_floor.stray_work_items))
            .collect()
    }

    /// Two work items in each of the two tanks of `dev`, one of them carrying the labels of both.
    fn floor_with_two_filled_tanks() -> FloorSnapshot {
        floor_snapshot_of(
            &floor_configuration_with_parked_tanks(),
            &synced_work_items(&[
                work_item(1)
                    .labelled(&["cat::dev", "waiting::client"])
                    .last_touched_on(december(10)),
                work_item(2).labelled(&["cat::dev", "waiting::client"]),
                work_item(3).labelled(&["cat::dev", "dev::stale"]),
                // Both labels: in the first tank only.
                work_item(4).labelled(&["cat::dev", "waiting::client", "dev::stale"]),
            ]),
        )
    }

    #[test]
    fn each_parked_tank_lists_its_own_work_items() {
        assert_eq!(
            parked_work_item_ids(&floor_with_two_filled_tanks(), 1),
            vec![vec![3, 4], vec![2, 1]]
        );
    }

    #[test]
    fn the_parked_tanks_of_a_line_are_in_the_order_of_the_configuration() {
        let floor_snapshot: FloorSnapshot = floor_with_two_filled_tanks();
        let parked_tank_floors: &Vec<ParkedFloor> =
            &floor_snapshot.line_floors[1].parked_tank_floors;
        assert_eq!(parked_tank_floors[0].label, Label::from("dev::stale"));
        assert_eq!(parked_tank_floors[1].label, Label::from("waiting::client"));
    }

    #[test]
    fn the_parked_count_of_the_floor_covers_every_tank() {
        let floor_snapshot: FloorSnapshot = floor_with_two_filled_tanks();
        assert_eq!(floor_snapshot.open_work_item_count, 4);
        assert_eq!(floor_snapshot.parked_work_item_count, 4);
        assert_eq!(floor_snapshot.off_floor_work_item_count, 0);
    }

    /// Work items 1 to 3 are parked on `dev`, 2 and 3 although they carry a step label and a storage label.
    fn floor_with_parked_and_other_work_items() -> FloorSnapshot {
        floor_snapshot_of(
            &floor_configuration_with_parked_tanks(),
            &synced_work_items(&[
                work_item(1)
                    .labelled(&["cat::dev", "dev::stale"])
                    .last_touched_on(december(10)),
                work_item(2).labelled(&["cat::dev", "dev::stale", "dev::doing"]),
                work_item(3).labelled(&["cat::dev", "dev::stale", "dev::backlog"]),
                // Without the category: spilled beside the line.
                work_item(4).labelled(&["dev::stale"]),
                // Closed: not parked.
                work_item(5)
                    .labelled(&["cat::dev", "dev::stale"])
                    .closed_on(december(8)),
                work_item(6).labelled(&["cat::dev", "dev::doing"]),
            ]),
        )
    }

    #[test]
    fn the_open_work_items_set_aside_are_in_the_parked_tank_of_their_line() {
        let floor_snapshot: FloorSnapshot = floor_with_parked_and_other_work_items();
        assert!(parked_work_item_ids(&floor_snapshot, 0).is_empty());
        assert_eq!(
            parked_work_item_ids(&floor_snapshot, 1),
            vec![vec![2, 3, 1], vec![]]
        );
        assert!(parked_work_item_ids(&floor_snapshot, 2).is_empty());
    }

    #[test]
    fn a_parked_work_item_is_neither_at_a_station_nor_in_the_storage() {
        let floor_snapshot: FloorSnapshot = floor_with_parked_and_other_work_items();
        let dev_floor: &LineFloor = &floor_snapshot.line_floors[1];
        assert_eq!(
            work_item_ids(&dev_floor.station_floors[0].floor_work_items),
            vec![6]
        );
        assert_eq!(dev_floor.storage_floor.as_ref().unwrap().work_item_count, 0);
    }

    #[test]
    fn a_work_item_with_a_parked_label_without_the_category_is_spilled() {
        assert_eq!(
            spilled_work_item_ids(&floor_with_parked_and_other_work_items(), 1),
            vec![4]
        );
    }
}
