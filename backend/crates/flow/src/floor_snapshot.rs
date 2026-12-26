//! The floor snapshot (everything the front end needs to draw the floor and its panels) and the one function that assembles it.

use crate::work_item_with_history::WorkItemWithHistory;
use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::synced_floor::SyncedFloor;
use serde::Serialize;
use ts_rs::TS;

use crate::feature_progress::{FeatureProgress, feature_progresses};
use crate::line_floor::{LineFloor, line_floors};
use crate::ore_patches::{OrePatch, ore_patches};
use crate::positioned_floor::PositionedFloor;
use crate::positioned_work_item::{PositionedWorkItem, positioned_work_items};
use crate::snapshot_period::SnapshotPeriod;
use crate::work_item_position::WorkItemPosition;
use crate::work_item_with_history::{shown_features, work_items_with_history};

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FloorSnapshot {
    /// In the order of the configuration.
    pub line_floors: Vec<LineFloor>,
    pub feature_progresses: Vec<FeatureProgress>,
    /// Released at the end of every line that `ends_at`, together; each line's own count is in its `LineFloor`.
    pub released_work_item_count: u32,
    /// Every open work item, on a line or not.
    pub open_work_item_count: u32,
    /// Open work items set aside in the parked tanks of the lines, all together; they count neither on the lines nor in `off_floor_work_item_count`.
    pub parked_work_item_count: u32,
    /// Open work items that no line holds: the spilled ones and the ore together.
    pub off_floor_work_item_count: u32,
    /// The open work items on no line that no line spilled, grouped into patches; empty when the configuration shows no ore.
    pub ore_patches: Vec<OrePatch>,
}

/// The floor as it stands at the `now` of the period.
pub fn floor_snapshot(
    floor_configuration: &FloorConfiguration,
    synced_floor: &SyncedFloor,
    snapshot_period: &SnapshotPeriod,
) -> FloorSnapshot {
    let work_items_with_history: Vec<WorkItemWithHistory<'_>> =
        work_items_with_history(floor_configuration, synced_floor);
    let positioned_work_items: Vec<PositionedWorkItem<'_>> = positioned_work_items(
        floor_configuration,
        work_items_with_history,
        snapshot_period.released_since,
    );
    let positioned_floor: PositionedFloor<'_> =
        PositionedFloor::new(floor_configuration, positioned_work_items, snapshot_period);

    let line_floors: Vec<LineFloor> = line_floors(&positioned_floor);

    FloorSnapshot {
        feature_progresses: feature_progresses(
            shown_features(synced_floor),
            &line_floors,
            &positioned_floor.positioned_work_items,
        ),
        line_floors,
        released_work_item_count: released_work_item_count(&positioned_floor.positioned_work_items),
        open_work_item_count: open_work_item_count(&positioned_floor.positioned_work_items),
        parked_work_item_count: parked_work_item_count(&positioned_floor.positioned_work_items),
        off_floor_work_item_count: off_floor_work_item_count(
            &positioned_floor.positioned_work_items,
        ),
        ore_patches: ore_patches(&positioned_floor),
    }
}

fn released_work_item_count(positioned_work_items: &[PositionedWorkItem]) -> u32 {
    positioned_work_items
        .iter()
        .filter(|positioned_work_item| positioned_work_item.released_from_line_index.is_some())
        .count() as u32
}

fn open_work_item_count(positioned_work_items: &[PositionedWorkItem]) -> u32 {
    positioned_work_items
        .iter()
        .filter(|positioned_work_item| positioned_work_item.open_work_item_position().is_some())
        .count() as u32
}

fn parked_work_item_count(positioned_work_items: &[PositionedWorkItem]) -> u32 {
    positioned_work_items
        .iter()
        .filter(|positioned_work_item| {
            matches!(
                positioned_work_item.open_work_item_position(),
                Some(WorkItemPosition::Parked { .. })
            )
        })
        .count() as u32
}

fn off_floor_work_item_count(positioned_work_items: &[PositionedWorkItem]) -> u32 {
    positioned_work_items
        .iter()
        .filter(|positioned_work_item| {
            positioned_work_item.open_work_item_position() == Some(WorkItemPosition::OffFloor)
        })
        .count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line_floor::exit_count::ExitCount;
    use crate::line_floor::station_state::StationState;
    use crate::line_floor::storage_floor::StorageFloor;
    use crate::test_fixtures::*;
    use factory_domain::feature::Feature;
    use factory_domain::label::Label;

    fn nothing_synced() -> SyncedFloor {
        SyncedFloor::default()
    }

    /// The floor on Friday 11 December, counting only what was closed since Wednesday 9 December.
    fn floor_snapshot_since_december_9(synced_floor: &SyncedFloor) -> FloorSnapshot {
        let snapshot_period: SnapshotPeriod = SnapshotPeriod {
            now: december(11),
            released_since: Some(december(9)),
        };
        floor_snapshot(
            &spec_and_dev_floor_configuration(),
            synced_floor,
            &snapshot_period,
        )
    }

    #[test]
    fn every_line_is_on_the_floor_even_when_nothing_is_synced() {
        let floor_snapshot: FloorSnapshot =
            floor_snapshot_of(&spec_and_dev_floor_configuration(), &nothing_synced());
        assert_eq!(floor_snapshot.line_floors.len(), 3);
        assert!(floor_snapshot.line_floors[2].station_floors.is_empty());
    }

    #[test]
    fn every_station_is_starved_when_nothing_is_synced() {
        let floor_snapshot: FloorSnapshot =
            floor_snapshot_of(&spec_and_dev_floor_configuration(), &nothing_synced());
        assert!(
            floor_snapshot
                .line_floors
                .iter()
                .flat_map(|line_floor| &line_floor.station_floors)
                .all(|station_floor| station_floor.station_state == StationState::Starved)
        );
    }

    #[test]
    fn every_count_is_zero_when_nothing_is_synced() {
        let floor_snapshot: FloorSnapshot =
            floor_snapshot_of(&spec_and_dev_floor_configuration(), &nothing_synced());
        assert_eq!(floor_snapshot.released_work_item_count, 0);
        assert_eq!(floor_snapshot.off_floor_work_item_count, 0);
        assert_eq!(floor_snapshot.open_work_item_count, 0);
    }

    /// Two work items on no line and two in the exit of `spec`, one of each closed on 8 December.
    fn off_floor_or_in_an_exit() -> SyncedFloor {
        synced_work_items(&[
            work_item(1).labelled(&["unrelated"]),
            work_item(2).labelled(&["spec::no-dev"]),
            work_item(3)
                .labelled(&["spec::no-dev"])
                .closed_on(december(8)),
            work_item(4).labelled(&["unrelated"]).closed_on(december(8)),
        ])
    }

    #[test]
    fn only_the_open_work_items_on_no_line_count_as_off_the_floor() {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &off_floor_or_in_an_exit(),
        );
        assert_eq!(floor_snapshot.off_floor_work_item_count, 1);
    }

    #[test]
    fn an_exit_counts_its_open_work_items_with_its_closed_ones() {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &off_floor_or_in_an_exit(),
        );
        assert_eq!(
            floor_snapshot.line_floors[0].exit_counts,
            vec![ExitCount {
                label: Label::from("spec::no-dev"),
                work_item_count: 2
            }]
        );
    }

    #[test]
    fn an_exit_leaves_out_the_work_items_closed_before_the_period() {
        let floor_snapshot: FloorSnapshot =
            floor_snapshot_since_december_9(&off_floor_or_in_an_exit());
        assert_eq!(
            floor_snapshot.line_floors[0].exit_counts[0].work_item_count,
            1
        );
    }

    /// Feature 7 has two work items released on 8 and 10 December, and one open. A fourth was closed on the feeding line.
    fn two_released_and_one_open_member() -> SyncedFloor {
        let feature: Feature = feature(7);
        SyncedFloor {
            work_items: vec![
                work_item(1)
                    .labelled(&["dev::review"])
                    .closed_on(december(8)),
                work_item(2)
                    .labelled(&["dev::review"])
                    .closed_on(december(10)),
                work_item(3)
                    .labelled(&["spec::draft"])
                    .closed_on(december(10)),
                work_item(4).labelled(&["dev::doing"]),
            ],
            feature_memberships: feature.memberships_of(&[1, 2, 4]),
            features: vec![feature],
            ..nothing_synced()
        }
    }

    #[test]
    fn the_work_items_closed_on_a_line_that_ends_are_released() {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &two_released_and_one_open_member(),
        );
        assert_eq!(floor_snapshot.released_work_item_count, 2);
        assert_eq!(
            floor_snapshot
                .line_floors
                .iter()
                .map(|line_floor| line_floor.released_work_item_count)
                .collect::<Vec<_>>(),
            vec![0, 2, 0]
        );
    }

    #[test]
    fn a_feature_counts_its_released_work_items_apart_from_its_open_ones() {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &two_released_and_one_open_member(),
        );
        let feature_progress: &FeatureProgress = &floor_snapshot.feature_progresses[0];
        assert_eq!(feature_progress.released_work_item_count, 2);
        assert_eq!(feature_progress.open_work_item_count, 1);
    }

    #[test]
    fn a_work_item_at_a_station_names_its_feature() {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &two_released_and_one_open_member(),
        );
        assert_eq!(
            floor_snapshot.line_floors[1].station_floors[0].floor_work_items[0].feature_ids,
            vec![7]
        );
    }

    #[test]
    fn the_work_items_closed_before_the_period_are_not_counted_as_released() {
        let floor_snapshot: FloorSnapshot =
            floor_snapshot_since_december_9(&two_released_and_one_open_member());
        assert_eq!(floor_snapshot.released_work_item_count, 1);
        assert_eq!(
            floor_snapshot.feature_progresses[0].released_work_item_count,
            1
        );
    }

    #[test]
    fn the_parked_work_items_have_a_count_of_their_own_apart_from_those_on_no_line() {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &floor_configuration_with_parked_tanks(),
            &synced_work_items(&[
                work_item(1).labelled(&["cat::dev", "dev::doing"]),
                work_item(2).labelled(&["cat::dev", "dev::stale"]),
                work_item(3).labelled(&["cat::dev", "dev::stale"]),
                work_item(4).labelled(&["cat::dev"]),
                work_item(5)
                    .labelled(&["cat::dev", "dev::stale"])
                    .closed_on(december(8)),
            ]),
        );
        assert_eq!(floor_snapshot.open_work_item_count, 4);
        assert_eq!(floor_snapshot.parked_work_item_count, 2);
        assert_eq!(floor_snapshot.off_floor_work_item_count, 1);
    }

    #[test]
    fn the_open_count_is_every_open_work_item_on_a_line_or_not() {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &floor_configuration_with_categories(),
            &synced_work_items(&[
                work_item(1).labelled(&["cat::dev", "dev::doing"]),
                work_item(2).labelled(&["cat::dev", "dev::backlog"]),
                work_item(3).labelled(&["cat::dev"]),
                work_item(4).labelled(&["cat::support"]),
                work_item(5)
                    .labelled(&["cat::dev", "dev::doing"])
                    .closed_on(december(8)),
            ]),
        );
        assert_eq!(floor_snapshot.open_work_item_count, 4);
        assert_eq!(floor_snapshot.off_floor_work_item_count, 2);
    }

    /// The support belts with a parked tank on the belt `haropa`, and work items of Haropa and of nobody in every place.
    fn floor_with_clients_everywhere() -> FloorSnapshot {
        let mut floor_configuration: FloorConfiguration = support_belts_floor_configuration();
        floor_configuration.lines[1] = floor_configuration.lines[1]
            .clone()
            .with_parked_tank("support::stale");
        floor_snapshot_of(
            &floor_configuration,
            &synced_work_items(&[
                work_item(1).labelled(&["cat::support", "support::doing", "Haropa"]),
                // Told by its project.
                work_item(2)
                    .labelled(&["cat::support", "support::doing"])
                    .in_project("acme/clients/haropa/support"),
                work_item(3).labelled(&["cat::support", "support::doing"]),
                work_item(4)
                    .labelled(&["cat::support", "support::new", "Haropa"])
                    .created_by_email(),
                work_item(5).labelled(&["cat::support", "support::new"]),
                work_item(6).labelled(&["cat::support", "support::stale", "Haropa"]),
                work_item(7).labelled(&["cat::support", "Haropa"]),
                work_item(8).labelled(&["cat::support"]),
            ]),
        )
    }

    fn haropa() -> Option<String> {
        Some("haropa".to_string())
    }

    #[test]
    fn a_work_item_at_a_station_names_its_client() {
        let floor_snapshot: FloorSnapshot = floor_with_clients_everywhere();
        let client_keys_at_station = |line_index: usize| -> Vec<Option<String>> {
            floor_snapshot.line_floors[line_index].station_floors[0]
                .floor_work_items
                .iter()
                .map(|floor_work_item| floor_work_item.client_key.clone())
                .collect()
        };
        assert_eq!(client_keys_at_station(1), vec![haropa(), haropa()]);
        assert_eq!(client_keys_at_station(2), vec![None]);
    }

    #[test]
    fn a_stored_work_item_names_its_client() {
        let floor_snapshot: FloorSnapshot = floor_with_clients_everywhere();
        let first_stored_client_key = |line_index: usize| {
            let storage_floor: Option<&StorageFloor> = floor_snapshot.line_floors[line_index]
                .storage_floor
                .as_ref();
            storage_floor.unwrap().stored_work_items[0]
                .client_key
                .clone()
        };
        assert_eq!(first_stored_client_key(0), haropa());
        assert_eq!(first_stored_client_key(2), None);
    }

    #[test]
    fn a_parked_work_item_names_its_client() {
        let floor_snapshot: FloorSnapshot = floor_with_clients_everywhere();
        assert_eq!(
            floor_snapshot.line_floors[1].parked_tank_floors[0].stray_work_items[0].client_key,
            haropa()
        );
    }

    #[test]
    fn a_spilled_work_item_names_its_client() {
        let floor_snapshot: FloorSnapshot = floor_with_clients_everywhere();
        let first_spilled_client_key = |line_index: usize| {
            floor_snapshot.line_floors[line_index].spilled_work_items[0]
                .client_key
                .clone()
        };
        assert_eq!(first_spilled_client_key(1), haropa());
        assert_eq!(first_spilled_client_key(2), None);
    }
}
