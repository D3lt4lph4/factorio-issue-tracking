//! Per feature: how many member items are released, how many are still open (and of those, not started), and where it is stuck.
//! Stored items, parked items and items on no line count as open and not started; they never make a feature stuck.

use factory_domain::feature::Feature;
use factory_domain::label::Label;
use serde::Serialize;
use ts_rs::TS;

use crate::line_floor::LineFloor;
use crate::line_floor::floor_work_item::FloorWorkItem;
use crate::line_floor::work_item_age::{AgeTone, WorkItemAge};
use crate::positioned_work_item::PositionedWorkItem;
use crate::work_item_position::WorkItemPosition;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FeatureProgress {
    #[ts(type = "number")]
    pub feature_id: i64,
    pub title: String,
    pub web_url: Option<String>,
    pub released_work_item_count: u32,
    /// Open member items: at a step, in a storage, in a parked tank, or on no line.
    pub open_work_item_count: u32,
    /// Of the open members, those not started: in a storage, in a parked tank, or on no line.
    pub not_started_work_item_count: u32,
    /// Set when a member on the floor is beyond twice its expected time: the step of the member with the worst ratio.
    pub stuck_at: Option<StuckAt>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StuckAt {
    pub line_key: String,
    pub step_label: Label,
}

/// One per feature, in the order given.
pub fn feature_progresses<'a>(
    features: impl Iterator<Item = &'a Feature>,
    line_floors: &[LineFloor],
    positioned_work_items: &[PositionedWorkItem],
) -> Vec<FeatureProgress> {
    features
        .map(|feature| {
            let positioned_member_work_items: Vec<&PositionedWorkItem> = positioned_work_items
                .iter()
                .filter(|positioned_work_item| {
                    positioned_work_item
                        .work_item_with_history
                        .feature_ids
                        .contains(&feature.id)
                })
                .collect();
            FeatureProgress {
                feature_id: feature.id,
                title: feature.title.clone(),
                web_url: feature.web_url.clone(),
                released_work_item_count: released_member_count(&positioned_member_work_items),
                open_work_item_count: open_member_count(&positioned_member_work_items),
                not_started_work_item_count: not_started_member_count(
                    &positioned_member_work_items,
                ),
                stuck_at: stuck_at(feature.id, line_floors),
            }
        })
        .collect()
}

fn released_member_count(positioned_member_work_items: &[&PositionedWorkItem]) -> u32 {
    positioned_member_work_items
        .iter()
        .filter(|positioned_member_work_item| {
            positioned_member_work_item
                .released_from_line_index
                .is_some()
        })
        .count() as u32
}

/// An open member standing in an exit left its line: it no longer counts.
fn open_member_count(positioned_member_work_items: &[&PositionedWorkItem]) -> u32 {
    let at_step_member_count: u32 = positioned_member_work_items
        .iter()
        .filter(|positioned_member_work_item| {
            matches!(
                positioned_member_work_item.open_work_item_position(),
                Some(WorkItemPosition::AtStep { .. })
            )
        })
        .count() as u32;
    at_step_member_count + not_started_member_count(positioned_member_work_items)
}

/// A member set aside in a parked tank is not started for its feature, like one on no line, whatever step it was at.
fn not_started_member_count(positioned_member_work_items: &[&PositionedWorkItem]) -> u32 {
    positioned_member_work_items
        .iter()
        .filter(|positioned_member_work_item| {
            matches!(
                positioned_member_work_item.open_work_item_position(),
                Some(
                    WorkItemPosition::InStorage { .. }
                        | WorkItemPosition::Parked { .. }
                        | WorkItemPosition::OffFloor
                )
            )
        })
        .count() as u32
}

/// A member of a feature at a step of a line.
struct MemberAtStep<'a> {
    line_key: &'a str,
    step_label: &'a Label,
    floor_work_item: &'a FloorWorkItem,
}

impl MemberAtStep<'_> {
    fn times_expected(&self) -> f64 {
        let work_item_age: WorkItemAge = WorkItemAge {
            days_in_step: self.floor_work_item.days_in_step,
            expected_days: self.floor_work_item.expected_days,
        };
        work_item_age.times_expected()
    }
}

/// The step of the member the most times over its expected time, the first of equals; `None` when no member is beyond twice its
/// expected time.
fn stuck_at(feature_id: i64, line_floors: &[LineFloor]) -> Option<StuckAt> {
    let members_at_steps: Vec<MemberAtStep<'_>> = members_at_steps(feature_id, line_floors);
    let is_stuck: bool = members_at_steps
        .iter()
        .any(|member_at_step| member_at_step.floor_work_item.age_tone == AgeTone::Beyond);
    if !is_stuck {
        return None;
    }
    let worst_member_at_step: MemberAtStep<'_> =
        members_at_steps
            .into_iter()
            .reduce(|worst_member_at_step, member_at_step| {
                if member_at_step.times_expected() > worst_member_at_step.times_expected() {
                    member_at_step
                } else {
                    worst_member_at_step
                }
            })?;
    Some(StuckAt {
        line_key: worst_member_at_step.line_key.to_string(),
        step_label: worst_member_at_step.step_label.clone(),
    })
}

/// Line by line and step by step, in the order of the configuration.
fn members_at_steps(feature_id: i64, line_floors: &[LineFloor]) -> Vec<MemberAtStep<'_>> {
    let mut members_at_steps: Vec<MemberAtStep<'_>> = Vec::new();
    for line_floor in line_floors {
        for station_floor in &line_floor.station_floors {
            for floor_work_item in &station_floor.floor_work_items {
                if floor_work_item.feature_ids.contains(&feature_id) {
                    members_at_steps.push(MemberAtStep {
                        line_key: &line_floor.key,
                        step_label: &station_floor.step_label,
                        floor_work_item,
                    });
                }
            }
        }
    }
    members_at_steps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::floor_snapshot::{FloorSnapshot, floor_snapshot};
    use crate::test_fixtures::*;
    use chrono::{DateTime, Utc};
    use factory_domain::feature::FeatureState;
    use factory_domain::floor_configuration::FloorConfiguration;
    use factory_domain::label_change::LabelChange;
    use factory_domain::synced_floor::SyncedFloor;
    use factory_domain::work_item::WorkItem;

    /// The line `dev`: a storage, then doing (4 days expected), review (2 days) and test (3 days).
    fn dev_floor_configuration() -> FloorConfiguration {
        floor_configuration(vec![
            line("dev")
                .with_storage("dev::backlog")
                .with_step(step("dev::doing").expecting_days(4.0))
                .with_step(step("dev::review").expecting_days(2.0))
                .with_step(step("dev::test").expecting_days(3.0)),
        ])
    }

    /// A work item of one or more features, with its history.
    struct Member {
        work_item: WorkItem,
        label_changes: Vec<LabelChange>,
        feature_ids: Vec<i64>,
    }

    /// An open work item on no line, of no feature yet.
    fn member(work_item_id: i64) -> Member {
        Member {
            work_item: work_item(work_item_id),
            label_changes: vec![],
            feature_ids: vec![],
        }
    }

    impl Member {
        fn of_features(mut self, feature_ids: &[i64]) -> Self {
            self.feature_ids = feature_ids.to_vec();
            self
        }

        fn at_step_since(mut self, step_label: &str, entered_at: DateTime<Utc>) -> Self {
            self.label_changes = vec![added(self.work_item.id, step_label, entered_at)];
            self.work_item = self.work_item.labelled(&[step_label]);
            self
        }

        fn stored(mut self) -> Self {
            self.work_item = self.work_item.labelled(&["dev::backlog"]);
            self
        }

        fn released(mut self) -> Self {
            self.work_item = self
                .work_item
                .labelled(&["dev::test"])
                .closed_on(december(10));
            self
        }
    }

    /// As they stand on Monday 28 December.
    fn members_on_the_floor() -> Vec<Member> {
        vec![
            // Feature 1: beyond (11 days of 4) at doing, worse ratio (6 of 2) at review.
            member(1)
                .of_features(&[1])
                .at_step_since("dev::doing", december(11)),
            member(2)
                .of_features(&[2])
                .at_step_since("dev::doing", december(25)),
            member(3)
                .of_features(&[1, 2])
                .at_step_since("dev::review", december(18)),
            // Feature 3: 5 days of 3, more than expected but not twice.
            member(4)
                .of_features(&[3])
                .at_step_since("dev::test", december(21)),
            member(5).of_features(&[4]).stored(),
            member(6).of_features(&[1, 4]).stored(),
        ]
    }

    /// The progress of one feature with the members on the floor and these others.
    fn progress_of(feature_id: i64, other_members: Vec<Member>) -> FeatureProgress {
        let mut synced_floor: SyncedFloor = SyncedFloor {
            features: vec![feature(feature_id)],
            ..SyncedFloor::default()
        };
        for member in members_on_the_floor().into_iter().chain(other_members) {
            for feature_id in member.feature_ids {
                synced_floor
                    .feature_memberships
                    .extend(feature(feature_id).memberships_of(&[member.work_item.id]));
            }
            synced_floor.label_changes.extend(member.label_changes);
            synced_floor.work_items.push(member.work_item);
        }
        let floor_snapshot: FloorSnapshot = floor_snapshot(
            &dev_floor_configuration(),
            &synced_floor,
            &everything_until(december(28)),
        );
        floor_snapshot.feature_progresses[0].clone()
    }

    #[test]
    fn a_stored_member_counts_as_open_but_not_started() {
        let progress_of_stored_only: FeatureProgress = progress_of(4, vec![]);
        assert_eq!(progress_of_stored_only.open_work_item_count, 2);
        assert_eq!(progress_of_stored_only.not_started_work_item_count, 2);
    }

    #[test]
    fn a_started_member_does_not_count_as_not_started() {
        let progress_with_one_stored: FeatureProgress = progress_of(1, vec![]);
        assert_eq!(progress_with_one_stored.open_work_item_count, 3);
        assert_eq!(progress_with_one_stored.not_started_work_item_count, 1);
    }

    #[test]
    fn a_stored_member_never_makes_its_feature_stuck() {
        assert_eq!(progress_of(4, vec![]).stuck_at, None);
    }

    #[test]
    fn a_feature_is_stuck_where_its_worst_member_is() {
        let released_members: Vec<Member> = (11..14)
            .map(|work_item_id| member(work_item_id).of_features(&[1]).released())
            .collect();
        let feature_progress: FeatureProgress = progress_of(1, released_members);
        assert_eq!(feature_progress.released_work_item_count, 3);
        assert_eq!(feature_progress.open_work_item_count, 3);
        assert_eq!(
            feature_progress.stuck_at,
            Some(StuckAt {
                line_key: "dev".to_string(),
                step_label: Label::from("dev::review")
            })
        );
    }

    #[test]
    fn a_feature_is_stuck_at_the_first_of_two_members_equally_late() {
        // 12 days of 4, then 9 days of 3.
        let equally_late_members: Vec<Member> = vec![
            member(21)
                .of_features(&[5])
                .at_step_since("dev::doing", december(10)),
            member(22)
                .of_features(&[5])
                .at_step_since("dev::test", december(15)),
        ];
        assert_eq!(
            progress_of(5, equally_late_members)
                .stuck_at
                .unwrap()
                .step_label,
            Label::from("dev::doing")
        );
    }

    #[test]
    fn a_feature_is_not_stuck_while_its_members_are_within_twice_their_expected_time() {
        let feature_progress: FeatureProgress = progress_of(3, vec![]);
        assert_eq!(feature_progress.open_work_item_count, 1);
        assert_eq!(feature_progress.released_work_item_count, 0);
        assert_eq!(feature_progress.stuck_at, None);
    }

    #[test]
    fn a_member_on_no_line_counts_as_open_but_not_started() {
        // Feature 4 has two stored members already.
        let members_on_no_line: Vec<Member> = (31..34)
            .map(|work_item_id| member(work_item_id).of_features(&[4]))
            .collect();
        let feature_progress: FeatureProgress = progress_of(4, members_on_no_line);
        assert_eq!(feature_progress.open_work_item_count, 5);
        assert_eq!(feature_progress.not_started_work_item_count, 5);
    }

    #[test]
    fn a_feature_whose_members_are_all_on_no_line_is_not_stuck() {
        let feature_progress: FeatureProgress = progress_of(
            9,
            vec![member(41).of_features(&[9]), member(42).of_features(&[9])],
        );
        assert_eq!(feature_progress.open_work_item_count, 2);
        assert_eq!(feature_progress.not_started_work_item_count, 2);
        assert_eq!(feature_progress.stuck_at, None);
    }

    #[test]
    fn a_feature_whose_members_are_all_released_has_nothing_open() {
        let feature_progress: FeatureProgress = progress_of(
            9,
            vec![
                member(51).of_features(&[9]).released(),
                member(52).of_features(&[9]).released(),
            ],
        );
        assert_eq!(feature_progress.released_work_item_count, 2);
        assert_eq!(feature_progress.open_work_item_count, 0);
        assert_eq!(feature_progress.stuck_at, None);
    }

    /// Work item 9, at a station, belongs to a feature open at its source, to a closed one, and to one whose source tells
    /// no state.
    fn floor_with_a_closed_feature() -> FloorSnapshot {
        let features: Vec<Feature> = vec![
            feature(1).in_state(FeatureState::Opened),
            feature(2).in_state(FeatureState::Closed),
            feature(3),
        ];
        floor_snapshot_of(
            &spec_and_dev_floor_configuration(),
            &SyncedFloor {
                work_items: vec![work_item(9).labelled(&["dev::doing"])],
                feature_memberships: features
                    .iter()
                    .flat_map(|feature| feature.memberships_of(&[9]))
                    .collect(),
                features,
                ..SyncedFloor::default()
            },
        )
    }

    #[test]
    fn a_feature_closed_at_its_source_has_no_card() {
        assert_eq!(
            floor_with_a_closed_feature()
                .feature_progresses
                .iter()
                .map(|feature_progress| feature_progress.feature_id)
                .collect::<Vec<_>>(),
            vec![1, 3]
        );
    }

    #[test]
    fn a_work_item_does_not_name_a_feature_closed_at_its_source() {
        assert_eq!(
            floor_with_a_closed_feature().line_floors[1].station_floors[0].floor_work_items[0]
                .feature_ids,
            vec![1, 3]
        );
    }

    /// The progress of the only feature, which all the work items belong to.
    fn progress_with_members(
        floor_configuration: &FloorConfiguration,
        member_work_items: &[WorkItem],
    ) -> FeatureProgress {
        let feature: Feature = feature(7);
        let member_ids: Vec<i64> = member_work_items
            .iter()
            .map(|work_item| work_item.id)
            .collect();
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            floor_configuration,
            &SyncedFloor {
                feature_memberships: feature.memberships_of(&member_ids),
                features: vec![feature],
                ..synced_work_items(member_work_items)
            },
        );
        floor_snapshot.feature_progresses[0].clone()
    }

    #[test]
    fn a_feature_counts_its_open_work_items_on_no_line_spilled_or_ore_as_not_started() {
        let feature_progress: FeatureProgress = progress_with_members(
            &floor_configuration_with_categories(),
            &[
                work_item(1).labelled(&["cat::dev", "dev::doing"]),
                // Spilled beside dev, then ore.
                work_item(2).labelled(&["cat::dev"]),
                work_item(3).labelled(&["cat::support"]),
                // Closed on no line: not counted.
                work_item(4).labelled(&["cat::dev"]).closed_on(december(8)),
            ],
        );
        assert_eq!(feature_progress.released_work_item_count, 0);
        assert_eq!(feature_progress.open_work_item_count, 3);
        assert_eq!(feature_progress.not_started_work_item_count, 2);
    }

    #[test]
    fn a_parked_member_counts_as_open_but_not_started() {
        let feature_progress: FeatureProgress = progress_with_members(
            &floor_configuration_with_parked_tanks(),
            &[
                work_item(1).labelled(&["cat::dev", "dev::doing"]),
                work_item(2).labelled(&["cat::dev", "dev::stale"]),
            ],
        );
        assert_eq!(feature_progress.open_work_item_count, 2);
        assert_eq!(feature_progress.not_started_work_item_count, 1);
    }
}
