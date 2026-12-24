//! The floor snapshot (everything the front end needs to draw the factory and its panels) and the one function that assembles it.

use factory_domain::factory::Factory;
use factory_domain::synced_factory::SyncedFactory;
use serde::Serialize;
use ts_rs::TS;

use crate::feature_progress::{FeatureProgress, feature_progresses};
use crate::item_position::ItemPosition;
use crate::line_floor::{LineFloor, line_floors};
use crate::ore_patches::{OrePatch, ore_patches};
use crate::positioned_factory::PositionedFactory;
use crate::positioned_work_item::{PositionedWorkItem, positioned_work_items};
use crate::snapshot_period::SnapshotPeriod;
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

/// The factory floor as it stands at the `now` of the period.
pub fn floor_snapshot(
    factory: &Factory,
    synced_factory: &SyncedFactory,
    snapshot_period: &SnapshotPeriod,
) -> FloorSnapshot {
    let work_items_with_history = work_items_with_history(factory, synced_factory);
    let positioned_work_items = positioned_work_items(
        factory,
        work_items_with_history,
        snapshot_period.released_since,
    );
    let positioned_factory =
        PositionedFactory::new(factory, positioned_work_items, snapshot_period);

    let line_floors = line_floors(&positioned_factory);

    FloorSnapshot {
        feature_progresses: feature_progresses(
            shown_features(synced_factory),
            &line_floors,
            &positioned_factory.positioned_work_items,
        ),
        line_floors,
        released_work_item_count: released_work_item_count(
            &positioned_factory.positioned_work_items,
        ),
        open_work_item_count: open_work_item_count(&positioned_factory.positioned_work_items),
        parked_work_item_count: parked_work_item_count(&positioned_factory.positioned_work_items),
        off_floor_work_item_count: off_floor_work_item_count(
            &positioned_factory.positioned_work_items,
        ),
        ore_patches: ore_patches(&positioned_factory),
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
        .filter(|positioned_work_item| positioned_work_item.open_item_position().is_some())
        .count() as u32
}

fn parked_work_item_count(positioned_work_items: &[PositionedWorkItem]) -> u32 {
    positioned_work_items
        .iter()
        .filter(|positioned_work_item| {
            matches!(
                positioned_work_item.open_item_position(),
                Some(ItemPosition::Parked { .. })
            )
        })
        .count() as u32
}

fn off_floor_work_item_count(positioned_work_items: &[PositionedWorkItem]) -> u32 {
    positioned_work_items
        .iter()
        .filter(|positioned_work_item| {
            positioned_work_item.open_item_position() == Some(ItemPosition::OffFloor)
        })
        .count() as u32
}

#[cfg(test)]
mod tests {
    use crate::floor_snapshot_fixtures::{
        categorised, closed, parking, snapshot, snapshot_of, snapshot_with,
    };
    use crate::line_floor::exit_count::ExitCount;
    use crate::line_floor::station_state::StationState;
    use crate::test_fixtures::{by_email, december, support_belts, with_parked, work_item};
    use factory_domain::feature::Feature;
    use factory_domain::feature_membership::FeatureMembership;

    #[test]
    fn empty_floor() {
        let floor = snapshot(&[], &[], &[]);
        assert_eq!(floor.line_floors.len(), 3);
        assert!(floor.line_floors[2].station_floors.is_empty());
        assert!(
            floor
                .line_floors
                .iter()
                .flat_map(|line_floor| &line_floor.station_floors)
                .all(|station_floor| station_floor.station_state == StationState::Starved)
        );
        assert_eq!(
            (
                floor.released_work_item_count,
                floor.off_floor_work_item_count
            ),
            (0, 0)
        );
    }

    #[test]
    fn off_floor_and_exits() {
        let work_items = [
            work_item(1, &["unrelated"]),
            work_item(2, &["spec::no-dev"]),
            closed(3, &["spec::no-dev"], 8),
            closed(4, &["unrelated"], 8),
        ];
        let floor = snapshot(&work_items, &[], &[]);
        assert_eq!(floor.off_floor_work_item_count, 1);
        assert_eq!(
            floor.line_floors[0].exit_counts,
            vec![ExitCount {
                label: "spec::no-dev".to_string(),
                work_item_count: 2
            }]
        );
        let recent = snapshot_with(&work_items, &[], &[], &[], &[], Some(december(9)));
        assert_eq!(recent.line_floors[0].exit_counts[0].work_item_count, 1);
    }

    #[test]
    fn released_in_total_and_per_feature() {
        let work_items = [
            closed(1, &["dev::review"], 8),
            closed(2, &["dev::review"], 10),
            closed(3, &["spec::draft"], 10),
            work_item(4, &["dev::doing"]),
        ];
        let features = [Feature {
            id: 7,
            source_ref: "7".to_string(),
            title: "Billing".to_string(),
            web_url: None,
            state: None,
            synced_at: december(7),
        }];
        let memberships = [
            FeatureMembership {
                work_item_id: 1,
                feature_id: 7,
            },
            FeatureMembership {
                work_item_id: 2,
                feature_id: 7,
            },
            FeatureMembership {
                work_item_id: 4,
                feature_id: 7,
            },
        ];
        let floor = snapshot_with(&work_items, &[], &[], &features, &memberships, None);
        assert_eq!(floor.released_work_item_count, 2);
        assert_eq!(
            floor
                .line_floors
                .iter()
                .map(|line| line.released_work_item_count)
                .collect::<Vec<_>>(),
            vec![0, 2, 0]
        );
        assert_eq!(
            (
                floor.feature_progresses[0].released_work_item_count,
                floor.feature_progresses[0].open_work_item_count
            ),
            (2, 1)
        );
        assert_eq!(
            floor.line_floors[1].station_floors[0].floor_items[0].feature_ids,
            vec![7]
        );
        let recent = snapshot_with(
            &work_items,
            &[],
            &[],
            &features,
            &memberships,
            Some(december(9)),
        );
        assert_eq!(
            (
                recent.released_work_item_count,
                recent.feature_progresses[0].released_work_item_count
            ),
            (1, 1)
        );
    }

    #[test]
    fn the_parked_items_have_a_count_of_their_own_apart_from_those_on_no_line() {
        let work_items = [
            work_item(1, &["cat::dev", "dev::doing"]),
            work_item(2, &["cat::dev", "dev::stale"]),
            work_item(3, &["cat::dev", "dev::stale"]),
            work_item(4, &["cat::dev"]),
            closed(5, &["cat::dev", "dev::stale"], 8),
        ];
        let floor = snapshot_of(&parking(), &work_items);
        assert_eq!(
            (
                floor.open_work_item_count,
                floor.parked_work_item_count,
                floor.off_floor_work_item_count
            ),
            (4, 2, 1)
        );
    }

    #[test]
    fn the_open_count_is_every_open_item_on_a_line_or_not() {
        let work_items = [
            work_item(1, &["cat::dev", "dev::doing"]),
            work_item(2, &["cat::dev", "dev::backlog"]),
            work_item(3, &["cat::dev"]),
            work_item(4, &["cat::support"]),
            closed(5, &["cat::dev", "dev::doing"], 8),
        ];
        let floor = snapshot_of(&categorised(), &work_items);
        assert_eq!(
            (floor.open_work_item_count, floor.off_floor_work_item_count),
            (4, 2)
        );
        assert_eq!(snapshot(&[], &[], &[]).open_work_item_count, 0);
    }

    #[test]
    fn an_open_work_item_names_its_client_wherever_it_is() {
        let mut belts = support_belts();
        belts.lines[1] = with_parked(belts.lines[1].clone(), "support::stale");
        let mut told_by_project = work_item(2, &["cat::support", "support::doing"]);
        told_by_project.project_path = "acme/clients/haropa/support".to_string();
        let work_items = [
            work_item(1, &["cat::support", "support::doing", "Haropa"]),
            told_by_project,
            work_item(3, &["cat::support", "support::doing"]),
            by_email(work_item(4, &["cat::support", "support::new", "Haropa"])),
            work_item(5, &["cat::support", "support::new"]),
            work_item(6, &["cat::support", "support::stale", "Haropa"]),
            work_item(7, &["cat::support", "Haropa"]),
            work_item(8, &["cat::support"]),
        ];
        let floor = snapshot_of(&belts, &work_items);
        let haropa = Some("haropa".to_string());
        let at_step = |line: usize| -> Vec<Option<String>> {
            floor.line_floors[line].station_floors[0]
                .floor_items
                .iter()
                .map(|floor_item| floor_item.client_key.clone())
                .collect()
        };
        assert_eq!(at_step(1), vec![haropa.clone(), haropa.clone()]);
        assert_eq!(at_step(2), vec![None]);
        let stored = |line: usize| {
            floor.line_floors[line]
                .storage_floor
                .as_ref()
                .unwrap()
                .stored_items[0]
                .client_key
                .clone()
        };
        assert_eq!((stored(0), stored(2)), (haropa.clone(), None));
        assert_eq!(
            floor.line_floors[1].parked_tank_floors[0].stray_items[0].client_key,
            haropa
        );
        assert_eq!(floor.line_floors[1].spilled_items[0].client_key, haropa);
        assert_eq!(floor.line_floors[2].spilled_items[0].client_key, None);
    }
}
