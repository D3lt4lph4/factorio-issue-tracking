//! The floor snapshot (everything the front end needs to draw the floor and its panels) and the one function that assembles it.

use crate::computed::floor_plan::FloorConfiguration;
use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;
use crate::computed::synced_floor::SyncedFloor;
use serde::Serialize;
use ts_rs::TS;

use crate::computed::ore_patches::{OrePatch, ore_patches};
use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;
use crate::computed::place_of_work_item::positioned_work_item::{
    PositionedWorkItem, positioned_work_items,
};
use crate::computed::place_of_work_item::work_item_position::WorkItemPosition;
use crate::computed::place_of_work_item::work_item_with_history::{
    shown_features, work_items_with_history,
};
use crate::computed::progress_of_features::{FeatureProgress, feature_progresses};
use crate::computed::served_floor::line_floor::{LineFloor, line_floors};
use crate::computed::served_floor::snapshot_period::SnapshotPeriod;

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
    /// The strays: the open work items spilled beside their line and those that no line holds, together.
    pub off_floor_work_item_count: u32,
    /// The open work items that no line holds, grouped into patches; empty when the configuration shows no ore.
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
        .filter(|positioned_work_item: &&PositionedWorkItem<'_>| {
            positioned_work_item.released_from_line_index.is_some()
        })
        .count() as u32
}

fn open_work_item_count(positioned_work_items: &[PositionedWorkItem]) -> u32 {
    positioned_work_items
        .iter()
        .filter(|positioned_work_item: &&PositionedWorkItem<'_>| {
            positioned_work_item.open_work_item_position().is_some()
        })
        .count() as u32
}

fn parked_work_item_count(positioned_work_items: &[PositionedWorkItem]) -> u32 {
    positioned_work_items
        .iter()
        .filter(|positioned_work_item: &&PositionedWorkItem<'_>| {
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
        .filter(|positioned_work_item: &&PositionedWorkItem<'_>| {
            matches!(
                positioned_work_item.open_work_item_position(),
                Some(WorkItemPosition::Spilled { .. } | WorkItemPosition::OnNoLine { .. })
            )
        })
        .count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregates::feature::Feature;
    use crate::aggregates::synced_work_item::work_item::WorkItem;
    use crate::computed::floor_plan::line_plan::Line;
    use crate::computed::served_floor::exit_count::ExitCount;
    use crate::computed::served_floor::floor_work_item::FloorWorkItem;
    use crate::computed::served_floor::station_floor::StationFloor;
    use crate::computed::stations::station_state::StationState;
    use crate::label::Label;
    use crate::test_fixtures::*;

    fn floor_with_nothing_synced() -> FloorSnapshot {
        floor_snapshot_of(&spec_and_dev_floor_configuration(), &SyncedFloor::default())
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
        let floor_snapshot: FloorSnapshot = floor_with_nothing_synced();
        let line_keys: Vec<&str> = floor_snapshot
            .line_floors
            .iter()
            .map(|line_floor: &LineFloor| line_floor.key.as_str())
            .collect();
        assert_eq!(line_keys, vec!["spec", "dev", "empty"]);
    }

    #[test]
    fn a_line_without_steps_has_no_station() {
        assert!(
            line_floor_of(&floor_with_nothing_synced(), "empty")
                .station_floors
                .is_empty()
        );
    }

    #[test]
    fn every_station_is_starved_when_nothing_is_synced() {
        assert!(
            floor_with_nothing_synced()
                .line_floors
                .iter()
                .flat_map(|line_floor: &LineFloor| &line_floor.station_floors)
                .all(|station_floor: &StationFloor| station_floor.station_state
                    == StationState::Starved)
        );
    }

    #[test]
    fn every_count_is_zero_when_nothing_is_synced() {
        let floor_snapshot: FloorSnapshot = floor_with_nothing_synced();
        assert_eq!(floor_snapshot.released_work_item_count, 0);
        assert_eq!(floor_snapshot.open_work_item_count, 0);
        assert_eq!(floor_snapshot.parked_work_item_count, 0);
        assert_eq!(floor_snapshot.off_floor_work_item_count, 0);
    }

    /// Two work items on no line and two in the exit of `spec`, one of each closed on 8 December.
    fn off_floor_or_in_an_exit() -> SyncedFloor {
        synced_floor_of(&[
            any_work_item().labelled(&["unrelated"]),
            any_work_item()
                .labelled(&["unrelated"])
                .closed_on(december(8)),
            any_work_item().labelled(&["cat::spec", "spec::no-dev"]),
            any_work_item()
                .labelled(&["cat::spec", "spec::no-dev"])
                .closed_on(december(8)),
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

    /// The only exit of `spec`, holding that many work items.
    fn exit_of_spec_counting(work_item_count: u32) -> Vec<ExitCount> {
        vec![ExitCount {
            label: Label::from("spec::no-dev"),
            work_item_count,
        }]
    }

    #[test]
    fn an_exit_counts_its_open_work_items_with_its_closed_ones() {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &off_floor_or_in_an_exit(),
        );
        assert_eq!(
            line_floor_of(&floor_snapshot, "spec").exit_counts,
            exit_of_spec_counting(2)
        );
    }

    #[test]
    fn an_exit_leaves_out_the_work_items_closed_before_the_period() {
        let floor_snapshot: FloorSnapshot =
            floor_snapshot_since_december_9(&off_floor_or_in_an_exit());
        assert_eq!(
            line_floor_of(&floor_snapshot, "spec").exit_counts,
            exit_of_spec_counting(1)
        );
    }

    const FEATURE_ID: i64 = 7;

    /// A feature has two work items released on 8 and 10 December, and one open. Another work item, of no feature, was
    /// closed on the feeding line.
    fn two_released_and_one_open_member() -> SyncedFloor {
        let feature: Feature = feature(FEATURE_ID);
        let work_item_released_on_december_8: WorkItem = any_work_item()
            .labelled(&["cat::dev", "dev::review"])
            .closed_on(december(8));
        let work_item_released_on_december_10: WorkItem = any_work_item()
            .labelled(&["cat::dev", "dev::review"])
            .closed_on(december(10));
        let open_member_work_item: WorkItem = any_work_item().labelled(&["cat::dev", "dev::doing"]);
        let work_item_closed_on_the_feeding_line: WorkItem = any_work_item()
            .labelled(&["cat::spec", "spec::draft"])
            .closed_on(december(10));
        SyncedFloor {
            feature_memberships: feature.memberships_of(&[
                work_item_released_on_december_8.id,
                work_item_released_on_december_10.id,
                open_member_work_item.id,
            ]),
            features: vec![feature],
            ..synced_floor_of(&[
                work_item_released_on_december_8,
                work_item_released_on_december_10,
                open_member_work_item,
                work_item_closed_on_the_feeding_line,
            ])
        }
    }

    #[test]
    fn the_floor_counts_as_released_the_work_items_closed_on_a_line_that_ends() {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &two_released_and_one_open_member(),
        );
        assert_eq!(floor_snapshot.released_work_item_count, 2);
    }

    #[test]
    fn each_line_counts_only_the_work_items_released_at_its_own_end() {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &two_released_and_one_open_member(),
        );
        let released_count_of = |line_key: &str| -> u32 {
            line_floor_of(&floor_snapshot, line_key).released_work_item_count
        };
        assert_eq!(released_count_of("spec"), 0);
        assert_eq!(released_count_of("dev"), 2);
        assert_eq!(released_count_of("empty"), 0);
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
            station_of_step(&floor_snapshot, "dev::doing").floor_work_items[0].feature_ids,
            vec![FEATURE_ID]
        );
    }

    #[test]
    fn the_floor_does_not_count_as_released_the_work_items_closed_before_the_period() {
        let floor_snapshot: FloorSnapshot =
            floor_snapshot_since_december_9(&two_released_and_one_open_member());
        assert_eq!(floor_snapshot.released_work_item_count, 1);
    }

    #[test]
    fn a_feature_does_not_count_as_released_its_work_items_closed_before_the_period() {
        let floor_snapshot: FloorSnapshot =
            floor_snapshot_since_december_9(&two_released_and_one_open_member());
        assert_eq!(
            floor_snapshot.feature_progresses[0].released_work_item_count,
            1
        );
    }

    #[test]
    fn the_open_parked_work_items_have_a_count_of_their_own_apart_from_those_on_no_line() {
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &floor_configuration_with_parked_tanks(),
            &synced_floor_of(&[
                // At a step.
                any_work_item().labelled(&["cat::dev", "dev::doing"]),
                // Parked.
                any_work_item().labelled(&["cat::dev", "dev::stale"]),
                any_work_item().labelled(&["cat::dev", "dev::stale"]),
                // On no line.
                any_work_item().labelled(&["cat::dev"]),
                // Closed.
                any_work_item()
                    .labelled(&["cat::dev", "dev::stale"])
                    .closed_on(december(8)),
            ]),
        );
        assert_eq!(floor_snapshot.parked_work_item_count, 2);
        assert_eq!(floor_snapshot.off_floor_work_item_count, 1);
    }

    /// Five work items: at a step, stored, spilled, ore and closed.
    fn floor_with_one_work_item_closed() -> FloorSnapshot {
        let work_item_at_step: WorkItem = any_work_item().labelled(&["cat::dev", "dev::doing"]);
        let stored_work_item: WorkItem = any_work_item().labelled(&["cat::dev", "dev::backlog"]);
        let spilled_work_item: WorkItem = any_work_item().labelled(&["cat::dev"]);
        let ore_work_item: WorkItem = any_work_item().labelled(&["cat::support"]);
        let closed_work_item: WorkItem = any_work_item()
            .labelled(&["cat::dev", "dev::doing"])
            .closed_on(december(8));
        floor_snapshot_of(
            &floor_configuration_with_ore(),
            &synced_floor_of(&[
                work_item_at_step,
                stored_work_item,
                spilled_work_item,
                ore_work_item,
                closed_work_item,
            ]),
        )
    }

    #[test]
    fn the_open_count_is_every_open_work_item_on_a_line_or_not() {
        assert_eq!(floor_with_one_work_item_closed().open_work_item_count, 4);
    }

    #[test]
    fn the_spilled_work_items_and_the_ore_together_are_off_the_floor() {
        assert_eq!(
            floor_with_one_work_item_closed().off_floor_work_item_count,
            2
        );
    }

    /// The support belts with a parked tank on the belt `haropa`, and work items of Haropa and of nobody in every place.
    fn floor_with_clients_everywhere() -> FloorSnapshot {
        floor_snapshot_of(
            &support_belts_floor_configuration().changing_line("haropa", |line: Line| {
                line.with_parked_tank("support::stale")
            }),
            &synced_floor_of(&[
                // At a station: of Haropa told by its label, of Haropa told by its project, of nobody.
                any_work_item().labelled(&["cat::support", "support::doing", "Haropa"]),
                any_work_item()
                    .labelled(&["cat::support", "support::doing"])
                    .in_project("acme/clients/haropa/support"),
                any_work_item().labelled(&["cat::support", "support::doing"]),
                // Stored: of Haropa by e-mail, of nobody.
                any_work_item()
                    .labelled(&["cat::support", "support::new", "Haropa"])
                    .created_by_email(),
                any_work_item().labelled(&["cat::support", "support::new"]),
                // Parked.
                any_work_item().labelled(&["cat::support", "support::stale", "Haropa"]),
                // Spilled: of Haropa, of nobody.
                any_work_item().labelled(&["cat::support", "Haropa"]),
                any_work_item().labelled(&["cat::support"]),
            ]),
        )
    }

    fn haropa_client_key() -> Option<String> {
        Some("haropa".to_string())
    }

    #[test]
    fn a_work_item_at_a_station_names_its_client_if_it_has_one() {
        let floor_snapshot: FloorSnapshot = floor_with_clients_everywhere();
        let client_keys_at_station = |line_key: &str| -> Vec<Option<String>> {
            station_at(line_floor_of(&floor_snapshot, line_key), "support::doing")
                .floor_work_items
                .iter()
                .map(|floor_work_item: &FloorWorkItem| floor_work_item.client_key.clone())
                .collect()
        };
        assert_eq!(
            client_keys_at_station("haropa"),
            vec![haropa_client_key(), haropa_client_key()]
        );
        assert_eq!(client_keys_at_station("support"), vec![None]);
    }

    #[test]
    fn a_stored_work_item_names_its_client_if_it_has_one() {
        let floor_snapshot: FloorSnapshot = floor_with_clients_everywhere();
        let first_stored_client_key = |line_key: &str| -> Option<String> {
            let line_floor: &LineFloor = line_floor_of(&floor_snapshot, line_key);
            line_floor.storage_floor.as_ref().unwrap().stored_work_items[0]
                .client_key
                .clone()
        };
        assert_eq!(first_stored_client_key("haropa-email"), haropa_client_key());
        assert_eq!(first_stored_client_key("support"), None);
    }

    #[test]
    fn a_parked_work_item_names_its_client() {
        let floor_snapshot: FloorSnapshot = floor_with_clients_everywhere();
        let haropa_line_floor: &LineFloor = line_floor_of(&floor_snapshot, "haropa");
        assert_eq!(
            haropa_line_floor.parked_tank_floors[0].stray_work_items[0].client_key,
            haropa_client_key()
        );
    }

    #[test]
    fn a_spilled_work_item_names_its_client_if_it_has_one() {
        let floor_snapshot: FloorSnapshot = floor_with_clients_everywhere();
        let first_spilled_client_key = |line_key: &str| -> Option<String> {
            line_floor_of(&floor_snapshot, line_key).spilled_work_items[0]
                .client_key
                .clone()
        };
        assert_eq!(first_spilled_client_key("haropa"), haropa_client_key());
        assert_eq!(first_spilled_client_key("support"), None);
    }
}
