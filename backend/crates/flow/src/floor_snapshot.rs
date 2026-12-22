//! The floor snapshot (everything the front end needs to draw the factory and its panels) and the one function that assembles it.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use factory_domain::factory::Factory;
use factory_domain::feature::{Feature, FeatureState};
use factory_domain::feature_membership::FeatureMembership;
use factory_domain::label_change::LabelChange;
use factory_domain::merge_request::MergeRequest;
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::client_of::client_of;
use crate::compiled_checks::CompiledChecks;
use crate::exit_count::{ExitCount, counts_in_exit, exit_counts};
use crate::feature_progress::{FeatureProgress, feature_progress};
use crate::item_age::{AgeTone, age_tone};
use crate::item_position::{ItemPosition, is_open, item_position};
use crate::item_schedule::{ItemSchedule, item_schedule};
use crate::item_warnings::{ItemWarning, item_warnings};
use crate::next_step::next_step;
use crate::ore_patches::{OrePatch, ore_by_group};
use crate::released::{closed_on_line, released_from_line};
use crate::silo::{Silo, silo};
use crate::spilled::spilled_from_line;
use crate::station_load::{ItemPlace, station_load};
use crate::station_state::{BeltState, Load, StationState, belt_state, station_state};
use crate::step_at::StepAt;
use crate::storage_floor::{StorageFloor, Stored, storage_floor};
use crate::stray_item::{StrayItem, stray_items};
use crate::time_in_step::days_in_step;

/// The validated configuration and the synced data the snapshot is computed from.
pub struct FloorInput<'a> {
    pub factory: &'a Factory,
    pub work_items: &'a [WorkItem],
    pub label_changes: &'a [LabelChange],
    pub merge_requests: &'a [MergeRequest],
    pub features: &'a [Feature],
    pub feature_memberships: &'a [FeatureMembership],
    pub now: DateTime<Utc>,
    /// Count only items released (or closed through an exit) at or after this instant; all of them when `None`.
    pub released_since: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FloorSnapshot {
    /// In the order of the configuration.
    pub lines: Vec<LineFloor>,
    pub features: Vec<FeatureProgress>,
    /// Released at the end of every line that `ends_at`, together; each line's own count is in its `LineFloor`.
    pub released: u32,
    /// Every open work item, on a line or not.
    pub open: u32,
    /// Open work items set aside in the parked tanks of the lines, all together; they count neither on the lines nor in `off_floor`.
    pub parked: u32,
    /// Open work items that no line holds: the spilled ones and the ore together.
    pub off_floor: u32,
    /// The open work items on no line that no line spilled, grouped into patches; empty when the configuration shows no ore.
    pub ore: Vec<OrePatch>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct LineFloor {
    pub key: String,
    /// One per step, in order.
    pub stations: Vec<StationFloor>,
    /// One per exit, in order.
    pub exits: Vec<ExitCount>,
    /// Work items released at the end of this line; always 0 for a line that feeds another.
    pub released: u32,
    /// The rockets of this line, one per iteration, carrying the work items closed after a last step on this line.
    pub silo: Silo,
    /// Open work items that fell off this line (its category and none of its labels, or one of its labels without its
    /// category), the longest untouched first.
    pub spilled: Vec<StrayItem>,
    /// One per parked tank of this line, in order.
    pub parked: Vec<ParkedFloor>,
    /// Items not started, before the first station; `None` when the line has no storage.
    pub storage: Option<StorageFloor>,
}

/// A parked tank of a line and the open work items set aside in it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ParkedFloor {
    pub name: String,
    pub label: String,
    /// The longest untouched first.
    pub items: Vec<StrayItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct StationFloor {
    pub step_label: String,
    pub state: StationState,
    /// The belt before the station.
    pub belt: BeltState,
    /// Oldest entry first; the first `places` are in work, the rest wait on the belt.
    pub items: Vec<FloorItem>,
    /// Items lacking a merge request or a reviewer the step requires.
    pub lacking_requirement: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FloorItem {
    #[ts(type = "number")]
    pub work_item_id: i64,
    #[ts(type = "number")]
    pub iid: i64,
    pub project_path: String,
    pub title: String,
    pub web_url: String,
    pub assignees: Vec<String>,
    /// Ids of the features the item belongs to; empty when none.
    #[ts(type = "Array<number>")]
    pub features: Vec<i64>,
    /// The key of the client the item belongs to, for example `haropa`; `None` when it belongs to no client.
    pub client: Option<String>,
    /// Working days since the item entered the step.
    pub days_in_step: f64,
    pub expected_days: f64,
    pub tone: AgeTone,
    pub schedule: ItemSchedule,
    pub warnings: Vec<ItemWarning>,
    pub place: ItemPlace,
    pub merge_requests: Vec<ItemMergeRequest>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ItemMergeRequest {
    pub repository: String,
    pub web_url: String,
    pub reviewers: Vec<String>,
}

/// An item on the floor before it is placed in work or waiting.
struct AtStep<'a> {
    item: &'a WorkItem,
    entered_at: DateTime<Utc>,
    several_steps: bool,
}

/// Merge requests in state `closed` (abandoned) are ignored; open and merged ones count.
pub fn floor_snapshot(input: &FloorInput) -> FloorSnapshot {
    let factory = input.factory;
    let mut history: HashMap<i64, Vec<&LabelChange>> = HashMap::new();
    for change in input.label_changes {
        history.entry(change.work_item_id).or_default().push(change);
    }
    let mut merge_requests: HashMap<i64, Vec<&MergeRequest>> = HashMap::new();
    for merge_request in input
        .merge_requests
        .iter()
        .filter(|mr| mr.state != "closed")
    {
        if let Some(work_item_id) = merge_request.work_item_id {
            merge_requests
                .entry(work_item_id)
                .or_default()
                .push(merge_request);
        }
    }
    // A feature closed at its source has no card, and the items no longer name it.
    let shown_features: Vec<Feature> = input
        .features
        .iter()
        .filter(|feature| feature.state != Some(FeatureState::Closed))
        .cloned()
        .collect();
    let mut item_features: HashMap<i64, Vec<i64>> = HashMap::new();
    for membership in input.feature_memberships.iter().filter(|membership| {
        shown_features
            .iter()
            .any(|feature| feature.id == membership.feature_id)
    }) {
        item_features
            .entry(membership.work_item_id)
            .or_default()
            .push(membership.feature_id);
    }
    let no_history: Vec<&LabelChange> = Vec::new();
    let no_ids: Vec<i64> = Vec::new();

    let mut at_steps: HashMap<StepAt, Vec<AtStep>> = HashMap::new();
    let mut stored_by_line: Vec<Vec<Stored>> = factory.lines.iter().map(|_| Vec::new()).collect();
    let mut exits = Vec::new();
    let mut open = 0;
    let mut off_floor = 0;
    let mut parked = 0;
    let mut released = 0;
    let mut released_by_line = vec![0_u32; factory.lines.len()];
    let mut released_by_feature: HashMap<i64, u32> = HashMap::new();
    let mut strays_by_feature: HashMap<i64, u32> = HashMap::new();
    let mut closed_by_line: Vec<Vec<&WorkItem>> = vec![Vec::new(); factory.lines.len()];
    let mut spilled_by_line: Vec<Vec<&WorkItem>> = vec![Vec::new(); factory.lines.len()];
    let mut parked_by_tank: Vec<Vec<Vec<&WorkItem>>> = factory
        .lines
        .iter()
        .map(|line| vec![Vec::new(); line.parked.len()])
        .collect();
    let mut ore: Vec<&WorkItem> = Vec::new();
    for item in input.work_items {
        let item_history = history.get(&item.id).unwrap_or(&no_history);
        if is_open(item) {
            open += 1;
        }
        if let Some(line) = closed_on_line(factory, item, item_history) {
            closed_by_line[line].push(item);
        }
        if let Some(line) = released_from_line(factory, item, item_history, input.released_since) {
            released += 1;
            released_by_line[line] += 1;
            for feature in item_features.get(&item.id).unwrap_or(&no_ids) {
                *released_by_feature.entry(*feature).or_default() += 1;
            }
        }
        match item_position(factory, item, item_history) {
            ItemPosition::AtStep {
                at,
                entered_at,
                several_steps,
            } if is_open(item) => at_steps.entry(at).or_default().push(AtStep {
                item,
                entered_at,
                several_steps,
            }),
            ItemPosition::InExit { line, exit } if counts_in_exit(item, input.released_since) => {
                exits.push((line, exit))
            }
            ItemPosition::InStorage { line, entered_at } if is_open(item) => stored_by_line[line]
                .push(Stored {
                    item,
                    entered_at,
                    features: item_features.get(&item.id).unwrap_or(&no_ids),
                    client: client_of(&factory.clients, item).map(|client| client.key.clone()),
                }),
            ItemPosition::Parked { line, tank } if is_open(item) => {
                parked += 1;
                // Set aside: for its features, not started like a stray.
                for feature in item_features.get(&item.id).unwrap_or(&no_ids) {
                    *strays_by_feature.entry(*feature).or_default() += 1;
                }
                parked_by_tank[line][tank].push(item);
            }
            ItemPosition::OffFloor if is_open(item) => {
                off_floor += 1;
                for feature in item_features.get(&item.id).unwrap_or(&no_ids) {
                    *strays_by_feature.entry(*feature).or_default() += 1;
                }
                match spilled_from_line(factory, item) {
                    Some(line) => spilled_by_line[line].push(item),
                    None => ore.push(item),
                }
            }
            _ => {}
        }
    }

    let loads: HashMap<StepAt, Load> = StepAt::all(factory)
        .map(|at| {
            let held = at_steps.get(&at).map_or(0, Vec::len);
            (
                at,
                Load {
                    held,
                    places: at.step_in(factory).places,
                },
            )
        })
        .collect();
    let checks = CompiledChecks::new(&factory.checks);
    let mut exits_per_line = exit_counts(factory, exits).into_iter();
    let lines: Vec<LineFloor> = factory
        .lines
        .iter()
        .enumerate()
        .map(|(line_index, line)| LineFloor {
            key: line.key.clone(),
            stations: (0..line.steps.len())
                .map(|step_index| {
                    let at = StepAt {
                        line: line_index,
                        step: step_index,
                    };
                    let stored_before = if step_index == 0 {
                        stored_by_line[line_index].len()
                    } else {
                        0
                    };
                    let state = station_state(
                        loads[&at],
                        next_step(factory, at).map(|next| loads[&next]),
                        stored_before,
                    );
                    let items: Vec<FloorItem> = station_load(
                        at_steps.remove(&at).unwrap_or_default(),
                        |entry| (entry.entered_at, entry.item.id),
                        at.step_in(factory).places,
                    )
                    .into_iter()
                    .map(|(entry, place)| {
                        floor_item(
                            input,
                            at,
                            &entry,
                            place,
                            &checks,
                            merge_requests
                                .get(&entry.item.id)
                                .map_or(&[][..], Vec::as_slice),
                            item_features.get(&entry.item.id).unwrap_or(&no_ids),
                        )
                    })
                    .collect();
                    StationFloor {
                        step_label: at.step_in(factory).label.clone(),
                        state,
                        belt: belt_state(state),
                        lacking_requirement: items
                            .iter()
                            .filter(|item| {
                                item.warnings
                                    .iter()
                                    .any(ItemWarning::is_missing_requirement)
                            })
                            .count() as u32,
                        items,
                    }
                })
                .collect(),
            exits: exits_per_line.next().unwrap_or_default(),
            released: released_by_line[line_index],
            silo: silo(
                input.work_items,
                &closed_by_line[line_index],
                input.now.date_naive(),
            ),
            spilled: stray_items(
                std::mem::take(&mut spilled_by_line[line_index]),
                &item_features,
                &factory.clients,
            ),
            parked: line
                .parked
                .iter()
                .enumerate()
                .map(|(tank_index, tank)| ParkedFloor {
                    name: tank.name.clone(),
                    label: tank.label.clone(),
                    items: stray_items(
                        std::mem::take(&mut parked_by_tank[line_index][tank_index]),
                        &item_features,
                        &factory.clients,
                    ),
                })
                .collect(),
            storage: line.storage.as_ref().map(|storage| {
                storage_floor(
                    storage,
                    &line.key,
                    std::mem::take(&mut stored_by_line[line_index]),
                    &checks,
                    input.now,
                )
            }),
        })
        .collect();

    FloorSnapshot {
        features: feature_progress(
            &shown_features,
            &lines,
            &released_by_feature,
            &strays_by_feature,
        ),
        lines,
        released,
        open,
        parked,
        off_floor,
        ore: if factory.ore {
            ore_by_group(
                &factory.gitlab.groups,
                ore,
                &item_features,
                &factory.clients,
            )
        } else {
            Vec::new()
        },
    }
}

fn floor_item(
    input: &FloorInput,
    at: StepAt,
    entry: &AtStep,
    place: ItemPlace,
    checks: &CompiledChecks,
    merge_requests: &[&MergeRequest],
    features: &[i64],
) -> FloorItem {
    let item = entry.item;
    let step = at.step_in(input.factory);
    let line = at.line_in(input.factory);
    let days = days_in_step(entry.entered_at, input.now);
    let warnings = item_warnings(
        item,
        step,
        &line.key,
        entry.several_steps,
        checks,
        merge_requests,
    );
    FloorItem {
        work_item_id: item.id,
        iid: item.iid,
        project_path: item.project_path.clone(),
        title: item.title.clone(),
        web_url: item.web_url.clone(),
        assignees: item.assignees.clone(),
        features: features.to_vec(),
        client: client_of(&input.factory.clients, item).map(|client| client.key.clone()),
        days_in_step: days,
        expected_days: step.expected_days,
        tone: age_tone(days, step.expected_days),
        schedule: item_schedule(input.factory, item, at, days, input.now),
        warnings,
        place,
        merge_requests: merge_requests
            .iter()
            .map(|merge_request| ItemMergeRequest {
                repository: merge_request.repository.clone(),
                web_url: merge_request.web_url.clone(),
                reviewers: merge_request.reviewers.clone(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        added, at, by_email, ends, factory, feeds, line, merge_request, review_step, step,
        support_belts, with_category, with_exit, with_parked, with_storage, work_item,
    };

    /// spec (one step, 1 place) feeds dev (storage of capacity 2; doing: 1 place, review: 1 place, requires merge request and reviewer).
    fn factory_under_test() -> Factory {
        factory(vec![
            with_exit(
                line("spec", vec![step("spec::draft", 1, 2.0)], feeds("dev")),
                "spec::no-dev",
            ),
            with_storage(
                line(
                    "dev",
                    vec![
                        step("dev::doing", 1, 2.0),
                        review_step("dev::review", 1, 1.0),
                    ],
                    ends(),
                ),
                "dev::backlog",
                Some(2),
            ),
            line("empty", vec![], ends()),
        ])
    }

    fn snapshot(
        items: &[WorkItem],
        changes: &[LabelChange],
        merge_requests: &[MergeRequest],
    ) -> FloorSnapshot {
        snapshot_with(items, changes, merge_requests, &[], &[], None)
    }

    fn snapshot_with(
        items: &[WorkItem],
        changes: &[LabelChange],
        merge_requests: &[MergeRequest],
        features: &[Feature],
        memberships: &[FeatureMembership],
        released_since: Option<DateTime<Utc>>,
    ) -> FloorSnapshot {
        floor_snapshot(&FloorInput {
            factory: &factory_under_test(),
            work_items: items,
            label_changes: changes,
            merge_requests,
            features,
            feature_memberships: memberships,
            now: at(11, 0),
            released_since,
        })
    }

    fn closed(id: i64, labels: &[&str], closed_on: u32) -> WorkItem {
        let mut item = work_item(id, labels);
        item.state = "closed".to_string();
        item.closed_at = Some(at(closed_on, 0));
        item
    }

    #[test]
    fn empty_floor() {
        let floor = snapshot(&[], &[], &[]);
        assert_eq!(floor.lines.len(), 3);
        assert!(floor.lines[2].stations.is_empty());
        assert!(
            floor
                .lines
                .iter()
                .flat_map(|l| &l.stations)
                .all(|s| s.state == StationState::Starved)
        );
        assert_eq!((floor.released, floor.off_floor), (0, 0));
    }

    #[test]
    fn line_feeding_a_bottleneck_is_blocked() {
        let items = [
            work_item(1, &["spec::draft"]),
            work_item(2, &["dev::doing"]),
            work_item(3, &["dev::doing"]),
        ];
        let floor = snapshot(&items, &[], &[]);
        let spec = &floor.lines[0].stations[0];
        let doing = &floor.lines[1].stations[0];
        assert_eq!(spec.state, StationState::Blocked);
        assert_eq!(spec.belt, BeltState::Moving);
        assert_eq!(doing.state, StationState::Bottleneck);
        assert_eq!(doing.belt, BeltState::Stopped);
        assert_eq!(floor.lines[1].stations[1].state, StationState::Starved);
    }

    #[test]
    fn stored_items_fill_the_storage_and_leave_the_first_station_idle() {
        let items = [
            work_item(1, &["dev::backlog"]),
            work_item(2, &["dev::backlog", "priority::1"]),
            work_item(3, &["dev::backlog", "dev::review"]),
        ];
        let floor = snapshot(&items, &[], &[]);
        let dev = &floor.lines[1];
        let storage = dev.storage.as_ref().unwrap();
        assert_eq!((storage.count, storage.overflowing), (2, false));
        assert_eq!(
            storage
                .items
                .iter()
                .map(|item| item.work_item_id)
                .collect::<Vec<_>>(),
            vec![2, 1]
        );
        assert_eq!(dev.stations[0].state, StationState::Idle);
        assert_eq!(dev.stations[1].items[0].work_item_id, 3);
        assert_eq!(floor.lines[0].storage, None);
        assert_eq!(floor.off_floor, 0);
    }

    #[test]
    fn a_full_storage_neither_blocks_the_feeding_line_nor_makes_a_bottleneck() {
        let mut items = vec![
            work_item(1, &["spec::draft"]),
            work_item(2, &["dev::doing"]),
        ];
        items.extend((10..15).map(|id| work_item(id, &["dev::backlog"])));
        let floor = snapshot(&items, &[], &[]);
        assert_eq!(floor.lines[0].stations[0].state, StationState::Running);
        assert_eq!(floor.lines[1].stations[0].state, StationState::Running);
        assert!(floor.lines[1].storage.as_ref().unwrap().overflowing);
    }

    #[test]
    fn closed_stored_items_are_not_in_the_storage() {
        let floor = snapshot(&[closed(1, &["dev::backlog"], 8)], &[], &[]);
        assert_eq!(floor.lines[1].storage.as_ref().unwrap().count, 0);
        assert_eq!(floor.lines[1].stations[0].state, StationState::Starved);
    }

    #[test]
    fn items_in_work_and_waiting_by_entry_time() {
        let items = [work_item(1, &["dev::doing"]), work_item(2, &["dev::doing"])];
        let changes = [
            added(1, "dev::doing", at(10, 0)),
            added(2, "dev::doing", at(9, 0)),
        ];
        let floor = snapshot(&items, &changes, &[]);
        let doing = &floor.lines[1].stations[0];
        let order: Vec<(i64, ItemPlace)> = doing
            .items
            .iter()
            .map(|i| (i.work_item_id, i.place))
            .collect();
        assert_eq!(order, vec![(2, ItemPlace::InWork), (1, ItemPlace::Waiting)]);
        assert_eq!(doing.items[0].days_in_step, 2.0);
        assert_eq!(doing.items[0].tone, AgeTone::Within);
    }

    #[test]
    fn item_with_two_step_labels_appears_once_with_a_warning() {
        let items = [work_item(1, &["spec::draft", "dev::doing"])];
        let changes = [
            added(1, "spec::draft", at(8, 0)),
            added(1, "dev::doing", at(9, 0)),
        ];
        let floor = snapshot(&items, &changes, &[]);
        assert!(floor.lines[0].stations[0].items.is_empty());
        assert_eq!(
            floor.lines[1].stations[0].items[0].warnings,
            vec![ItemWarning::SeveralSteps]
        );
    }

    #[test]
    fn off_floor_and_exits() {
        let items = [
            work_item(1, &["unrelated"]),
            work_item(2, &["spec::no-dev"]),
            closed(3, &["spec::no-dev"], 8),
            closed(4, &["unrelated"], 8),
        ];
        let floor = snapshot(&items, &[], &[]);
        assert_eq!(floor.off_floor, 1);
        assert_eq!(
            floor.lines[0].exits,
            vec![ExitCount {
                label: "spec::no-dev".to_string(),
                count: 2
            }]
        );
        let recent = snapshot_with(&items, &[], &[], &[], &[], Some(at(9, 0)));
        assert_eq!(recent.lines[0].exits[0].count, 1);
    }

    #[test]
    fn requirement_counts_and_closed_merge_requests_ignored() {
        let items = [
            work_item(1, &["dev::review"]),
            work_item(2, &["dev::review"]),
            work_item(3, &["dev::review"]),
        ];
        let mut abandoned = merge_request(30, 3, "web", &["cm"]);
        abandoned.state = "closed".to_string();
        let merge_requests = [
            merge_request(10, 1, "api", &["ak"]),
            merge_request(11, 1, "connectors", &[]),
            merge_request(20, 2, "web", &["lm"]),
            abandoned,
        ];
        let floor = snapshot(&items, &[], &merge_requests);
        let review = &floor.lines[1].stations[1];
        assert_eq!(review.lacking_requirement, 2);
        assert_eq!(review.items[0].merge_requests.len(), 2);
        assert_eq!(
            review.items[0].warnings,
            vec![ItemWarning::NoReviewer {
                repository: "connectors".to_string()
            }]
        );
        assert!(review.items[1].warnings.is_empty());
        assert_eq!(review.items[2].warnings, vec![ItemWarning::NoMergeRequest]);
        assert!(review.items[2].merge_requests.is_empty());
    }

    #[test]
    fn released_in_total_and_per_feature() {
        let items = [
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
            synced_at: at(7, 0),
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
        let floor = snapshot_with(&items, &[], &[], &features, &memberships, None);
        assert_eq!(floor.released, 2);
        assert_eq!(
            floor
                .lines
                .iter()
                .map(|line| line.released)
                .collect::<Vec<_>>(),
            vec![0, 2, 0]
        );
        assert_eq!((floor.features[0].released, floor.features[0].open), (2, 1));
        assert_eq!(floor.lines[1].stations[0].items[0].features, vec![7]);
        let recent = snapshot_with(&items, &[], &[], &features, &memberships, Some(at(9, 0)));
        assert_eq!((recent.released, recent.features[0].released), (1, 1));
    }

    /// The iteration of 22 November to 19 December 2026, which contains the `now` of these tests.
    fn in_december(mut item: WorkItem) -> WorkItem {
        item.iteration = Some(factory_domain::iteration::Iteration {
            title: String::new(),
            start_date: chrono::NaiveDate::from_ymd_opt(2026, 11, 22),
            due_date: chrono::NaiveDate::from_ymd_opt(2026, 12, 19),
        });
        item
    }

    fn loaded(floor: &FloorSnapshot, line: usize) -> Vec<i64> {
        floor.lines[line]
            .silo
            .loading_items
            .iter()
            .map(|item| item.work_item_id)
            .collect()
    }

    #[test]
    fn every_line_has_a_silo_loaded_with_the_items_closed_on_it() {
        let items = [
            in_december(closed(1, &["dev::review"], 8)),
            // Open: in no rocket.
            in_december(work_item(2, &["dev::doing"])),
            // Closed on the feeding line: in its rocket, and not released.
            closed(3, &["spec::draft"], 8),
        ];
        let floor = snapshot(&items, &[], &[]);
        assert_eq!(loaded(&floor, 0), vec![3]);
        assert_eq!(loaded(&floor, 1), vec![1]);
        assert_eq!(floor.lines[1].silo.loading.as_ref().unwrap().count, 1);
        assert!(floor.lines[1].silo.launched.is_empty());
        // A line where nothing was closed has the rocket of the same iteration, empty.
        assert_eq!(floor.lines[2].silo.loading.as_ref().unwrap().count, 0);
        assert_eq!(
            (
                floor.lines[0].released,
                floor.lines[1].released,
                floor.released
            ),
            (0, 1, 1)
        );
    }

    #[test]
    fn an_item_that_moved_on_to_the_next_line_is_in_no_rocket_until_it_is_closed_there() {
        let history = [
            added(1, "spec::draft", at(8, 0)),
            added(1, "dev::doing", at(9, 0)),
        ];
        let open = [in_december(work_item(1, &["dev::doing"]))];
        let floor = snapshot(&open, &history, &[]);
        assert_eq!(
            (floor.lines[0].silo.total, floor.lines[1].silo.total),
            (0, 0)
        );

        // Closed, its labels removed: the history tells its last step was on `dev`.
        let done = [in_december(closed(1, &[], 10))];
        let floor = snapshot(&done, &history, &[]);
        assert_eq!(
            (floor.lines[0].silo.total, floor.lines[1].silo.total),
            (0, 1)
        );
        assert_eq!(loaded(&floor, 1), vec![1]);
    }

    #[test]
    fn an_item_closed_through_an_exit_or_never_started_is_in_no_rocket() {
        let items = [
            in_december(closed(1, &["spec::draft", "spec::no-dev"], 8)),
            in_december(closed(2, &["dev::backlog"], 8)),
        ];
        let floor = snapshot(&items, &[], &[]);
        assert!(floor.lines.iter().all(|line| line.silo.total == 0));
    }

    #[test]
    fn without_iterations_the_silo_has_no_rocket_and_keeps_the_total() {
        let floor = snapshot(&[closed(1, &["dev::review"], 8)], &[], &[]);
        let silo = &floor.lines[1].silo;
        assert_eq!((silo.loading.as_ref(), silo.launched.len()), (None, 0));
        assert_eq!((silo.total, floor.lines[1].released), (1, 1));
    }

    /// spec (category `cat::spec`) feeds dev (category `cat::dev`, with a storage); `ops` has no category. The ore is shown.
    fn categorised() -> Factory {
        let mut factory = factory(vec![
            with_category(
                line("spec", vec![step("spec::draft", 1, 2.0)], feeds("dev")),
                "cat::spec",
            ),
            with_category(
                with_storage(
                    line("dev", vec![step("dev::doing", 1, 2.0)], ends()),
                    "dev::backlog",
                    None,
                ),
                "cat::dev",
            ),
            line("ops", vec![step("ops::doing", 1, 2.0)], ends()),
        ]);
        factory.ore = true;
        factory
    }

    fn snapshot_of(factory: &Factory, items: &[WorkItem]) -> FloorSnapshot {
        floor_snapshot(&FloorInput {
            factory,
            work_items: items,
            label_changes: &[],
            merge_requests: &[],
            features: &[],
            feature_memberships: &[],
            now: at(11, 0),
            released_since: None,
        })
    }

    fn ids(items: &[FloorItem]) -> Vec<i64> {
        items.iter().map(|item| item.work_item_id).collect()
    }

    #[test]
    fn an_item_is_on_a_line_with_a_category_only_with_the_category_and_a_label_of_the_line() {
        let items = [
            work_item(1, &["dev::doing"]),
            work_item(2, &["dev::doing", "cat::dev"]),
            work_item(3, &["dev::backlog"]),
            work_item(4, &["dev::backlog", "cat::dev"]),
            // A line without a category: the step alone.
            work_item(5, &["ops::doing"]),
        ];
        let floor = snapshot_of(&categorised(), &items);
        assert_eq!(ids(&floor.lines[1].stations[0].items), vec![2]);
        let storage = floor.lines[1].storage.as_ref().unwrap();
        assert_eq!((storage.count, storage.items[0].work_item_id), (1, 4));
        assert_eq!(ids(&floor.lines[2].stations[0].items), vec![5]);
        // Without the category they lie beside the line whose label they carry, and count as on no line.
        assert_eq!(spilled(&floor, 1), vec![1, 3]);
        assert!(floor.ore.is_empty());
        assert_eq!((floor.open, floor.off_floor), (5, 2));
    }

    #[test]
    fn the_ore_is_one_patch_per_subgroup_or_project_of_the_read_group() {
        let mut factory = categorised();
        factory.gitlab.groups = vec!["acme/product".to_string()];
        let in_project = |id: i64, labels: &[&str], project_path: &str| {
            let mut item = work_item(id, labels);
            item.project_path = project_path.to_string();
            item
        };
        let items = [
            in_project(1, &["cat::support"], "acme/product/mobile/app"),
            in_project(2, &[], "acme/product/mobile/proxy"),
            in_project(3, &["cat::prospection"], "acme/product/roadmap"),
            // Spilled beside dev: in no patch.
            in_project(4, &["cat::dev"], "acme/product/mobile/app"),
        ];
        let floor = snapshot_of(&factory, &items);
        assert_eq!(
            patches(&floor),
            vec![("mobile", vec![1, 2]), ("roadmap", vec![3])]
        );
    }

    fn spilled(floor: &FloorSnapshot, line: usize) -> Vec<i64> {
        floor.lines[line]
            .spilled
            .iter()
            .map(|item| item.work_item_id)
            .collect()
    }

    fn patches(floor: &FloorSnapshot) -> Vec<(&str, Vec<i64>)> {
        floor
            .ore
            .iter()
            .map(|patch| {
                (
                    patch.name.as_str(),
                    patch.items.iter().map(|item| item.work_item_id).collect(),
                )
            })
            .collect()
    }

    #[test]
    fn an_open_item_of_a_line_category_with_none_of_its_labels_is_spilled_beside_it() {
        let mut recent = work_item(1, &["cat::dev", "dev::stale"]);
        recent.updated_at = at(10, 0);
        let mut old = work_item(2, &["cat::dev"]);
        old.updated_at = at(8, 0);
        let items = [
            recent,
            old,
            // On the line: not spilled.
            work_item(3, &["cat::dev", "dev::doing"]),
            // Closed: never spilled.
            closed(4, &["cat::dev"], 8),
            // Two categories: the first line in file order.
            work_item(5, &["cat::dev", "cat::spec"]),
        ];
        let floor = snapshot_of(&categorised(), &items);
        assert_eq!(spilled(&floor, 0), vec![5]);
        // The longest untouched first.
        assert_eq!(spilled(&floor, 1), vec![2, 1]);
        assert!(spilled(&floor, 2).is_empty());
        assert!(floor.ore.is_empty());
        assert_eq!(floor.off_floor, 3);
    }

    #[test]
    fn every_other_open_item_on_no_line_is_ore() {
        let items = [
            work_item(1, &["cat::support"]),
            work_item(2, &["cat::support"]),
            work_item(3, &[]),
            work_item(4, &["cat::prospection"]),
            // Spilled, on a line, closed: no ore.
            work_item(5, &["cat::dev"]),
            work_item(6, &["ops::doing"]),
            closed(7, &["cat::support"], 8),
        ];
        let floor = snapshot_of(&categorised(), &items);
        assert_eq!(patches(&floor), vec![("group/project", vec![1, 2, 3, 4])]);
        assert_eq!(floor.ore[0].count, 4);
        // Spilled and ore together.
        assert_eq!(floor.off_floor, 5);
    }

    #[test]
    fn a_feature_closed_at_its_source_has_no_card_and_is_not_named_on_the_items() {
        let feature = |id: i64, state| Feature {
            id,
            source_ref: id.to_string(),
            title: format!("Feature {id}"),
            web_url: None,
            state,
            synced_at: at(7, 0),
        };
        let features = [
            feature(1, Some(FeatureState::Opened)),
            feature(2, Some(FeatureState::Closed)),
            // A source that tells no state: shown.
            feature(3, None),
        ];
        let member = |feature_id| FeatureMembership {
            work_item_id: 9,
            feature_id,
        };
        let memberships = [member(1), member(2), member(3)];
        let items = [work_item(9, &["dev::doing"])];
        let floor = snapshot_with(&items, &[], &[], &features, &memberships, None);
        assert_eq!(
            floor
                .features
                .iter()
                .map(|card| card.feature_id)
                .collect::<Vec<_>>(),
            vec![1, 3]
        );
        assert_eq!(floor.lines[1].stations[0].items[0].features, vec![1, 3]);
    }

    #[test]
    fn a_feature_counts_its_open_items_on_no_line_spilled_or_ore_as_not_started() {
        let features = [Feature {
            id: 7,
            source_ref: "7".to_string(),
            title: "Billing".to_string(),
            web_url: None,
            state: None,
            synced_at: at(7, 0),
        }];
        let items = [
            work_item(1, &["cat::dev", "dev::doing"]),
            // Spilled beside dev, then ore.
            work_item(2, &["cat::dev"]),
            work_item(3, &["cat::support"]),
            // Closed on no line: not counted.
            closed(4, &["cat::dev"], 8),
        ];
        let memberships: Vec<FeatureMembership> = (1..=4)
            .map(|work_item_id| FeatureMembership {
                work_item_id,
                feature_id: 7,
            })
            .collect();
        let floor = floor_snapshot(&FloorInput {
            factory: &categorised(),
            work_items: &items,
            label_changes: &[],
            merge_requests: &[],
            features: &features,
            feature_memberships: &memberships,
            now: at(11, 0),
            released_since: None,
        });
        let card = &floor.features[0];
        assert_eq!((card.released, card.open, card.not_started), (0, 3, 2));
    }

    /// `categorised`, whose line dev parks `dev::stale`, then `waiting::client`.
    fn parking() -> Factory {
        let mut factory = categorised();
        factory.lines[1] = with_parked(
            with_parked(factory.lines[1].clone(), "dev::stale"),
            "waiting::client",
        );
        factory
    }

    /// The ids in each parked tank of the line, in order.
    fn parked(floor: &FloorSnapshot, line: usize) -> Vec<Vec<i64>> {
        floor.lines[line]
            .parked
            .iter()
            .map(|tank| tank.items.iter().map(|item| item.work_item_id).collect())
            .collect()
    }

    #[test]
    fn each_parked_tank_lists_its_own_items_and_the_total_counts_them_all() {
        let mut touched_last = work_item(1, &["cat::dev", "waiting::client"]);
        touched_last.updated_at = at(10, 0);
        let items = [
            touched_last,
            work_item(2, &["cat::dev", "waiting::client"]),
            work_item(3, &["cat::dev", "dev::stale"]),
            // Both labels: in the first tank only.
            work_item(4, &["cat::dev", "waiting::client", "dev::stale"]),
        ];
        let floor = snapshot_of(&parking(), &items);
        assert_eq!(parked(&floor, 1), vec![vec![3, 4], vec![2, 1]]);
        let tanks = &floor.lines[1].parked;
        assert_eq!(
            (tanks[0].label.as_str(), tanks[1].label.as_str()),
            ("dev::stale", "waiting::client")
        );
        assert_eq!((floor.open, floor.parked, floor.off_floor), (4, 4, 0));
    }

    #[test]
    fn the_open_items_set_aside_are_in_the_parked_tank_of_their_line_and_nowhere_else() {
        let mut touched_last = work_item(1, &["cat::dev", "dev::stale"]);
        touched_last.updated_at = at(10, 0);
        let items = [
            touched_last,
            // Parked although it carries a step label, then a storage label.
            work_item(2, &["cat::dev", "dev::stale", "dev::doing"]),
            work_item(3, &["cat::dev", "dev::stale", "dev::backlog"]),
            // Without the category: spilled beside the line.
            work_item(4, &["dev::stale"]),
            // Closed: not parked.
            closed(5, &["cat::dev", "dev::stale"], 8),
            work_item(6, &["cat::dev", "dev::doing"]),
        ];
        let floor = snapshot_of(&parking(), &items);
        assert_eq!(parked(&floor, 1), vec![vec![2, 3, 1], vec![]]);
        assert!(parked(&floor, 0).is_empty() && parked(&floor, 2).is_empty());
        assert_eq!(spilled(&floor, 1), vec![4]);
        assert_eq!(ids(&floor.lines[1].stations[0].items), vec![6]);
        assert_eq!(floor.lines[1].storage.as_ref().unwrap().count, 0);
    }

    #[test]
    fn the_parked_items_have_a_count_of_their_own_apart_from_those_on_no_line() {
        let items = [
            work_item(1, &["cat::dev", "dev::doing"]),
            work_item(2, &["cat::dev", "dev::stale"]),
            work_item(3, &["cat::dev", "dev::stale"]),
            work_item(4, &["cat::dev"]),
            closed(5, &["cat::dev", "dev::stale"], 8),
        ];
        let floor = snapshot_of(&parking(), &items);
        assert_eq!((floor.open, floor.parked, floor.off_floor), (4, 2, 1));
    }

    #[test]
    fn a_feature_counts_its_parked_items_as_open_and_not_started() {
        let features = [Feature {
            id: 7,
            source_ref: "7".to_string(),
            title: "Billing".to_string(),
            web_url: None,
            state: None,
            synced_at: at(7, 0),
        }];
        let items = [
            work_item(1, &["cat::dev", "dev::doing"]),
            work_item(2, &["cat::dev", "dev::stale"]),
        ];
        let memberships: Vec<FeatureMembership> = (1..=2)
            .map(|work_item_id| FeatureMembership {
                work_item_id,
                feature_id: 7,
            })
            .collect();
        let floor = floor_snapshot(&FloorInput {
            factory: &parking(),
            work_items: &items,
            label_changes: &[],
            merge_requests: &[],
            features: &features,
            feature_memberships: &memberships,
            now: at(11, 0),
            released_since: None,
        });
        let card = &floor.features[0];
        assert_eq!((card.open, card.not_started), (2, 1));
    }

    #[test]
    fn a_parked_spilled_or_ore_item_lists_the_features_it_belongs_to() {
        let features = [Feature {
            id: 7,
            source_ref: "7".to_string(),
            title: "Billing".to_string(),
            web_url: None,
            state: None,
            synced_at: at(7, 0),
        }];
        let items = [
            // Parked, spilled, ore; then one of each in no feature.
            work_item(1, &["cat::dev", "dev::stale"]),
            work_item(2, &["cat::dev"]),
            work_item(3, &["cat::support"]),
            work_item(4, &["cat::dev", "dev::stale"]),
            work_item(5, &["cat::dev"]),
            work_item(6, &["cat::support"]),
        ];
        let memberships: Vec<FeatureMembership> = (1..=3)
            .map(|work_item_id| FeatureMembership {
                work_item_id,
                feature_id: 7,
            })
            .collect();
        let floor = floor_snapshot(&FloorInput {
            factory: &parking(),
            work_items: &items,
            label_changes: &[],
            merge_requests: &[],
            features: &features,
            feature_memberships: &memberships,
            now: at(11, 0),
            released_since: None,
        });
        let features_of = |items: &[StrayItem]| -> Vec<(i64, Vec<i64>)> {
            items
                .iter()
                .map(|item| (item.work_item_id, item.features.clone()))
                .collect()
        };
        assert_eq!(
            features_of(&floor.lines[1].parked[0].items),
            vec![(1, vec![7]), (4, vec![])]
        );
        assert_eq!(
            features_of(&floor.lines[1].spilled),
            vec![(2, vec![7]), (5, vec![])]
        );
        assert_eq!(
            features_of(&floor.ore[0].items),
            vec![(3, vec![7]), (6, vec![])]
        );
    }

    #[test]
    fn the_open_count_is_every_open_item_on_a_line_or_not() {
        let items = [
            work_item(1, &["cat::dev", "dev::doing"]),
            work_item(2, &["cat::dev", "dev::backlog"]),
            work_item(3, &["cat::dev"]),
            work_item(4, &["cat::support"]),
            closed(5, &["cat::dev", "dev::doing"], 8),
        ];
        let floor = snapshot_of(&categorised(), &items);
        assert_eq!((floor.open, floor.off_floor), (4, 2));
        assert_eq!(snapshot(&[], &[], &[]).open, 0);
    }

    #[test]
    fn without_the_ore_there_is_no_patch_and_the_off_floor_count_is_unchanged() {
        let mut factory = categorised();
        factory.ore = false;
        let items = [work_item(1, &["cat::support"]), work_item(2, &[])];
        let floor = snapshot_of(&factory, &items);
        assert!(floor.ore.is_empty());
        assert_eq!(floor.off_floor, 2);
    }

    #[test]
    fn each_belt_of_a_shared_process_shows_only_the_work_items_it_takes() {
        let items = [
            work_item(1, &["cat::support", "support::doing", "Haropa"]),
            by_email(work_item(2, &["cat::support", "support::doing", "Haropa"])),
            work_item(3, &["cat::support", "support::doing"]),
            // In the storages, then spilled.
            by_email(work_item(4, &["cat::support", "support::new", "Haropa"])),
            work_item(5, &["cat::support", "support::new"]),
            work_item(6, &["cat::support", "Haropa"]),
            // Closed after its step: in the rocket of its belt.
            closed(7, &["cat::support", "support::doing", "Haropa"], 8),
        ];
        let floor = snapshot_of(&support_belts(), &items);
        let on_step = |line: usize| ids(&floor.lines[line].stations[0].items);
        let stored = |line: usize| floor.lines[line].storage.as_ref().unwrap().count;
        assert_eq!(
            (on_step(0), on_step(1), on_step(2)),
            (vec![2], vec![1], vec![3])
        );
        assert_eq!((stored(0), stored(1), stored(2)), (1, 0, 1));
        assert_eq!(spilled(&floor, 1), vec![6]);
        assert!(spilled(&floor, 0).is_empty() && spilled(&floor, 2).is_empty());
        let total = |line: usize| floor.lines[line].silo.total;
        assert_eq!((total(0), total(1), total(2)), (0, 1, 0));
    }

    #[test]
    fn an_open_work_item_names_its_client_wherever_it_is() {
        let mut belts = support_belts();
        belts.lines[1] = with_parked(belts.lines[1].clone(), "support::stale");
        let mut told_by_project = work_item(2, &["cat::support", "support::doing"]);
        told_by_project.project_path = "acme/clients/haropa/support".to_string();
        let items = [
            work_item(1, &["cat::support", "support::doing", "Haropa"]),
            told_by_project,
            work_item(3, &["cat::support", "support::doing"]),
            by_email(work_item(4, &["cat::support", "support::new", "Haropa"])),
            work_item(5, &["cat::support", "support::new"]),
            work_item(6, &["cat::support", "support::stale", "Haropa"]),
            work_item(7, &["cat::support", "Haropa"]),
            work_item(8, &["cat::support"]),
        ];
        let floor = snapshot_of(&belts, &items);
        let haropa = Some("haropa".to_string());
        let at_step = |line: usize| -> Vec<Option<String>> {
            floor.lines[line].stations[0]
                .items
                .iter()
                .map(|item| item.client.clone())
                .collect()
        };
        assert_eq!(at_step(1), vec![haropa.clone(), haropa.clone()]);
        assert_eq!(at_step(2), vec![None]);
        let stored = |line: usize| {
            floor.lines[line].storage.as_ref().unwrap().items[0]
                .client
                .clone()
        };
        assert_eq!((stored(0), stored(2)), (haropa.clone(), None));
        assert_eq!(floor.lines[1].parked[0].items[0].client, haropa);
        assert_eq!(floor.lines[1].spilled[0].client, haropa);
        assert_eq!(floor.lines[2].spilled[0].client, None);
    }
}
