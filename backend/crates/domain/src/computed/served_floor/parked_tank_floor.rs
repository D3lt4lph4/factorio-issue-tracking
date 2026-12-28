//! The parked tanks of a line with the open work items set aside in each.

use crate::computed::floor_plan::parked_tank_plan::ParkedTankPlan;
use crate::computed::place_of_work_item::positioned_work_item::PositionedWorkItem;
use crate::label::Label;
use serde::Serialize;
use ts_rs::TS;

use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;
use crate::computed::place_of_work_item::stray_work_item::{StrayWorkItem, stray_work_items};
use crate::computed::place_of_work_item::work_item_position::WorkItemPosition;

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
        .parked_tanks
        .iter()
        .enumerate()
        .map(
            |(parked_tank_index, parked_tank): (usize, &ParkedTankPlan)| {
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
                            .filter(|positioned_work_item: &&PositionedWorkItem<'_>| {
                                positioned_work_item.open_work_item_position()
                                    == Some(&work_item_position_in_tank)
                            })
                            .map(|positioned_work_item: &PositionedWorkItem<'_>| {
                                &positioned_work_item.work_item_with_history
                            })
                            .collect(),
                    ),
                }
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::computed::served_floor::floor_snapshot::FloorSnapshot;
    use crate::computed::served_floor::line_floor::LineFloor;
    use crate::computed::served_floor::parked_tank_floor::ParkedFloor;
    use crate::label::Label;
    use crate::test_fixtures::*;

    /// The ids in each parked tank of the line, in order.
    fn parked_work_item_ids(floor_snapshot: &FloorSnapshot, line_key: &str) -> Vec<Vec<i64>> {
        line_floor_of(floor_snapshot, line_key)
            .parked_tank_floors
            .iter()
            .map(|parked_floor: &ParkedFloor| work_item_ids(&parked_floor.stray_work_items))
            .collect()
    }

    const WAITING_TOUCHED_LAST_ID: i64 = 1;
    const WAITING_ID: i64 = 2;
    const STALE_ID: i64 = 3;
    const STALE_AND_WAITING_ID: i64 = 4;

    /// Four work items, all in the two tanks of `dev`: `dev::stale`, then `waiting::client`.
    fn floor_with_two_filled_tanks() -> FloorSnapshot {
        floor_snapshot_of(
            &floor_configuration_with_parked_tanks(),
            &synced_floor_of(&[
                work_item(WAITING_TOUCHED_LAST_ID)
                    .labelled(&["cat::dev", "waiting::client"])
                    .last_touched_on(december(10)),
                work_item(WAITING_ID).labelled(&["cat::dev", "waiting::client"]),
                work_item(STALE_ID).labelled(&["cat::dev", "dev::stale"]),
                // In the first tank only.
                work_item(STALE_AND_WAITING_ID).labelled(&[
                    "cat::dev",
                    "waiting::client",
                    "dev::stale",
                ]),
            ]),
        )
    }

    #[test]
    fn each_parked_tank_lists_its_own_work_items() {
        assert_eq!(
            parked_work_item_ids(&floor_with_two_filled_tanks(), "dev"),
            vec![
                vec![STALE_ID, STALE_AND_WAITING_ID],
                vec![WAITING_ID, WAITING_TOUCHED_LAST_ID]
            ]
        );
    }

    #[test]
    fn the_parked_tanks_of_a_line_are_in_the_order_of_the_configuration() {
        let floor_snapshot: FloorSnapshot = floor_with_two_filled_tanks();
        let parked_labels: Vec<&Label> = line_floor_of(&floor_snapshot, "dev")
            .parked_tank_floors
            .iter()
            .map(|parked_tank_floor: &ParkedFloor| &parked_tank_floor.label)
            .collect();
        assert_eq!(
            parked_labels,
            vec![&Label::from("dev::stale"), &Label::from("waiting::client")]
        );
    }

    #[test]
    fn the_parked_count_of_the_floor_covers_every_tank() {
        assert_eq!(floor_with_two_filled_tanks().parked_work_item_count, 4);
    }

    #[test]
    fn the_parked_work_items_count_as_open() {
        assert_eq!(floor_with_two_filled_tanks().open_work_item_count, 4);
    }

    #[test]
    fn the_parked_work_items_do_not_count_as_off_the_floor() {
        assert_eq!(floor_with_two_filled_tanks().off_floor_work_item_count, 0);
    }

    const PARKED_TOUCHED_LAST_ID: i64 = 1;
    const PARKED_WITH_STEP_LABEL_ID: i64 = 2;
    const PARKED_WITH_STORAGE_LABEL_ID: i64 = 3;
    const WITHOUT_MAIN_LABEL_ID: i64 = 4;
    const CLOSED_ID: i64 = 5;
    const AT_STEP_ID: i64 = 6;

    /// Three work items parked on `dev`, and three that are not.
    fn floor_with_parked_and_other_work_items() -> FloorSnapshot {
        floor_snapshot_of(
            &floor_configuration_with_parked_tanks(),
            &synced_floor_of(&[
                work_item(PARKED_TOUCHED_LAST_ID)
                    .labelled(&["cat::dev", "dev::stale"])
                    .last_touched_on(december(10)),
                work_item(PARKED_WITH_STEP_LABEL_ID).labelled(&[
                    "cat::dev",
                    "dev::stale",
                    "dev::doing",
                ]),
                work_item(PARKED_WITH_STORAGE_LABEL_ID).labelled(&[
                    "cat::dev",
                    "dev::stale",
                    "dev::backlog",
                ]),
                // On no line: the parked label alone parks nothing.
                work_item(WITHOUT_MAIN_LABEL_ID).labelled(&["dev::stale"]),
                work_item(CLOSED_ID)
                    .labelled(&["cat::dev", "dev::stale"])
                    .closed_on(december(8)),
                work_item(AT_STEP_ID).labelled(&["cat::dev", "dev::doing"]),
            ]),
        )
    }

    #[test]
    fn the_open_work_items_set_aside_are_in_the_parked_tank_of_their_line() {
        assert_eq!(
            parked_work_item_ids(&floor_with_parked_and_other_work_items(), "dev"),
            vec![
                vec![
                    PARKED_WITH_STEP_LABEL_ID,
                    PARKED_WITH_STORAGE_LABEL_ID,
                    PARKED_TOUCHED_LAST_ID
                ],
                vec![]
            ]
        );
    }

    #[test]
    fn a_line_without_a_parked_tank_shows_none() {
        let floor_snapshot: FloorSnapshot = floor_with_parked_and_other_work_items();
        assert!(parked_work_item_ids(&floor_snapshot, "spec").is_empty());
        assert!(parked_work_item_ids(&floor_snapshot, "ops").is_empty());
    }

    #[test]
    fn a_parked_work_item_with_a_step_label_is_not_at_the_station() {
        let floor_snapshot: FloorSnapshot = floor_with_parked_and_other_work_items();
        assert_eq!(
            work_item_ids(&station_of_step(&floor_snapshot, "dev::doing").floor_work_items),
            vec![AT_STEP_ID]
        );
    }

    #[test]
    fn a_parked_work_item_with_the_storage_label_is_not_in_the_storage() {
        let floor_snapshot: FloorSnapshot = floor_with_parked_and_other_work_items();
        let dev_line_floor: &LineFloor = line_floor_of(&floor_snapshot, "dev");
        assert_eq!(
            dev_line_floor
                .storage_floor
                .as_ref()
                .unwrap()
                .work_item_count,
            0
        );
    }
}
