//! Per feature: how many member items are released, how many are still open (and of those, not started), and where it is stuck.
//! Stored items, parked items and items on no line count as open and not started; they never make a feature stuck.

use crate::aggregates::feature::Feature;
use crate::label::Label;
use serde::Serialize;
use ts_rs::TS;

use crate::computed::age_of_work_item::{AgeTone, WorkItemAge};
use crate::computed::place_of_work_item::positioned_work_item::PositionedWorkItem;
use crate::computed::place_of_work_item::work_item_position::WorkItemPosition;
use crate::computed::served_floor::floor_work_item::FloorWorkItem;
use crate::computed::served_floor::line_floor::LineFloor;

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
        .map(|feature: &Feature| {
            let positioned_member_work_items: Vec<&PositionedWorkItem> = positioned_work_items
                .iter()
                .filter(|positioned_work_item: &&PositionedWorkItem<'_>| {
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
        .filter(|positioned_member_work_item: &&&PositionedWorkItem<'_>| {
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
        .filter(|positioned_member_work_item: &&&PositionedWorkItem<'_>| {
            matches!(
                positioned_member_work_item.open_work_item_position(),
                Some(WorkItemPosition::AtStep { .. })
            )
        })
        .count() as u32;
    at_step_member_count + not_started_member_count(positioned_member_work_items)
}

/// A member set aside in a parked tank is not started for its feature, like one spilled or on no line, whatever step it was at.
fn not_started_member_count(positioned_member_work_items: &[&PositionedWorkItem]) -> u32 {
    positioned_member_work_items
        .iter()
        .filter(|positioned_member_work_item: &&&PositionedWorkItem<'_>| {
            matches!(
                positioned_member_work_item.open_work_item_position(),
                Some(
                    WorkItemPosition::InStorage { .. }
                        | WorkItemPosition::Parked { .. }
                        | WorkItemPosition::Spilled { .. }
                        | WorkItemPosition::OnNoLine { .. }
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
        .any(|member_at_step: &MemberAtStep<'_>| {
            member_at_step.floor_work_item.age_tone == AgeTone::Beyond
        });
    if !is_stuck {
        return None;
    }
    let worst_member_at_step: MemberAtStep<'_> = members_at_steps.into_iter().reduce(
        |worst_member_at_step: MemberAtStep<'_>, member_at_step: MemberAtStep<'_>| {
            if member_at_step.times_expected() > worst_member_at_step.times_expected() {
                member_at_step
            } else {
                worst_member_at_step
            }
        },
    )?;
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
    use crate::aggregates::feature::feature_state::FeatureState;
    use crate::aggregates::synced_work_item::feature_membership::FeatureMembership;
    use crate::aggregates::synced_work_item::label_change::LabelChange;
    use crate::aggregates::synced_work_item::work_item::WorkItem;
    use crate::computed::floor_plan::FloorConfiguration;
    use crate::computed::served_floor::floor_snapshot::{FloorSnapshot, floor_snapshot};
    use crate::computed::synced_floor::SyncedFloor;
    use crate::test_fixtures::*;
    use chrono::{DateTime, Utc};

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

    /// A work item of a feature, with its history.
    struct Member {
        work_item: WorkItem,
        label_changes: Vec<LabelChange>,
    }

    fn member_on_no_line() -> Member {
        Member {
            work_item: any_work_item(),
            label_changes: vec![],
        }
    }

    fn member_at_step_since(step_label: &str, entered_at: DateTime<Utc>) -> Member {
        let work_item: WorkItem = any_work_item().labelled(&["cat::dev", step_label]);
        Member {
            label_changes: vec![added(work_item.id, step_label, entered_at)],
            work_item,
        }
    }

    fn stored_member() -> Member {
        Member {
            work_item: any_work_item().labelled(&["cat::dev", "dev::backlog"]),
            label_changes: vec![],
        }
    }

    fn released_member() -> Member {
        Member {
            work_item: any_work_item()
                .labelled(&["cat::dev", "dev::test"])
                .closed_on(december(10)),
            label_changes: vec![],
        }
    }

    /// The progress of a feature with these members only, on the line `dev`, on Monday 28 December.
    fn progress_on_december_28(members: Vec<Member>) -> FeatureProgress {
        let feature: Feature = any_feature();
        let member_ids: Vec<i64> = members
            .iter()
            .map(|member: &Member| member.work_item.id)
            .collect();
        let mut synced_floor: SyncedFloor = SyncedFloor {
            feature_memberships: feature.memberships_of(&member_ids),
            features: vec![feature],
            ..SyncedFloor::default()
        };
        for member in members {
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
        let feature_progress: FeatureProgress = progress_on_december_28(vec![stored_member()]);
        assert_eq!(feature_progress.open_work_item_count, 1);
        assert_eq!(feature_progress.not_started_work_item_count, 1);
    }

    #[test]
    fn a_member_at_a_step_counts_as_open_and_as_started() {
        let feature_progress: FeatureProgress =
            progress_on_december_28(vec![member_at_step_since("dev::doing", december(25))]);
        assert_eq!(feature_progress.open_work_item_count, 1);
        assert_eq!(feature_progress.not_started_work_item_count, 0);
    }

    #[test]
    fn a_member_at_a_step_does_not_count_as_released() {
        let feature_progress: FeatureProgress =
            progress_on_december_28(vec![member_at_step_since("dev::doing", december(25))]);
        assert_eq!(feature_progress.released_work_item_count, 0);
    }

    #[test]
    fn a_stored_member_never_makes_its_feature_stuck() {
        let feature_progress: FeatureProgress = progress_on_december_28(vec![stored_member()]);
        assert_eq!(feature_progress.stuck_at, None);
    }

    #[test]
    fn a_feature_is_stuck_where_the_member_the_most_times_over_its_expected_time_is() {
        let member_after_eleven_days_of_four: Member =
            member_at_step_since("dev::doing", december(11));
        let member_after_six_days_of_two: Member =
            member_at_step_since("dev::review", december(18));
        let feature_progress: FeatureProgress = progress_on_december_28(vec![
            member_after_eleven_days_of_four,
            member_after_six_days_of_two,
        ]);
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
        let member_after_twelve_days_of_four: Member =
            member_at_step_since("dev::doing", december(10));
        let member_after_nine_days_of_three: Member =
            member_at_step_since("dev::test", december(15));
        let feature_progress: FeatureProgress = progress_on_december_28(vec![
            member_after_twelve_days_of_four,
            member_after_nine_days_of_three,
        ]);
        assert_eq!(
            feature_progress.stuck_at.unwrap().step_label,
            Label::from("dev::doing")
        );
    }

    #[test]
    fn a_feature_is_not_stuck_while_its_members_are_within_twice_their_expected_time() {
        let member_after_five_days_of_three: Member =
            member_at_step_since("dev::test", december(21));
        let feature_progress: FeatureProgress =
            progress_on_december_28(vec![member_after_five_days_of_three]);
        assert_eq!(feature_progress.stuck_at, None);
    }

    #[test]
    fn a_member_on_no_line_counts_as_open_but_not_started() {
        let feature_progress: FeatureProgress = progress_on_december_28(vec![member_on_no_line()]);
        assert_eq!(feature_progress.open_work_item_count, 1);
        assert_eq!(feature_progress.not_started_work_item_count, 1);
    }

    #[test]
    fn a_feature_whose_members_are_all_on_no_line_is_not_stuck() {
        let feature_progress: FeatureProgress =
            progress_on_december_28(vec![member_on_no_line(), member_on_no_line()]);
        assert_eq!(feature_progress.stuck_at, None);
    }

    #[test]
    fn a_released_member_counts_as_released_and_no_longer_as_open() {
        let feature_progress: FeatureProgress = progress_on_december_28(vec![released_member()]);
        assert_eq!(feature_progress.released_work_item_count, 1);
        assert_eq!(feature_progress.open_work_item_count, 0);
    }

    #[test]
    fn a_feature_whose_members_are_all_released_is_not_stuck() {
        let feature_progress: FeatureProgress =
            progress_on_december_28(vec![released_member(), released_member()]);
        assert_eq!(feature_progress.stuck_at, None);
    }

    #[test]
    fn a_feature_counts_all_its_members_and_no_other_work_item() {
        const BILLING_ID: i64 = 1;
        const PORTAL_ID: i64 = 2;
        const OF_BILLING_ID: i64 = 11;
        const OF_BILLING_AND_PORTAL_ID: i64 = 12;
        const OF_PORTAL_ID: i64 = 13;
        const OF_PORTAL_TOO_ID: i64 = 14;

        let billing_feature: Feature = feature(BILLING_ID);
        let portal_feature: Feature = feature(PORTAL_ID);
        let billing_feature_memberships: Vec<FeatureMembership> =
            billing_feature.memberships_of(&[OF_BILLING_ID, OF_BILLING_AND_PORTAL_ID]);
        let portal_feature_memberships: Vec<FeatureMembership> = portal_feature.memberships_of(&[
            OF_BILLING_AND_PORTAL_ID,
            OF_PORTAL_ID,
            OF_PORTAL_TOO_ID,
        ]);
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &dev_floor_configuration(),
            &SyncedFloor {
                features: vec![billing_feature, portal_feature],
                feature_memberships: [billing_feature_memberships, portal_feature_memberships]
                    .concat(),
                ..synced_floor_of(&[
                    work_item(OF_BILLING_ID),
                    work_item(OF_BILLING_AND_PORTAL_ID),
                    work_item(OF_PORTAL_ID),
                    work_item(OF_PORTAL_TOO_ID),
                ])
            },
        );
        let feature_ids_and_open_counts: Vec<(i64, u32)> = floor_snapshot
            .feature_progresses
            .iter()
            .map(|feature_progress: &FeatureProgress| {
                (
                    feature_progress.feature_id,
                    feature_progress.open_work_item_count,
                )
            })
            .collect();
        assert_eq!(
            feature_ids_and_open_counts,
            vec![(BILLING_ID, 2), (PORTAL_ID, 3)]
        );
    }

    const OPEN_FEATURE_ID: i64 = 1;
    const CLOSED_FEATURE_ID: i64 = 2;
    const FEATURE_WITHOUT_STATE_ID: i64 = 3;

    /// One work item, at `dev::doing`, that belongs to a feature open at its source, to a closed one, and to one whose
    /// source tells no state.
    fn floor_with_a_closed_feature() -> FloorSnapshot {
        let features: Vec<Feature> = vec![
            feature(OPEN_FEATURE_ID).in_state(FeatureState::Opened),
            feature(CLOSED_FEATURE_ID).in_state(FeatureState::Closed),
            feature(FEATURE_WITHOUT_STATE_ID),
        ];
        let work_item: WorkItem = any_work_item().labelled(&["cat::dev", "dev::doing"]);
        floor_snapshot_of(
            &dev_floor_configuration(),
            &SyncedFloor {
                feature_memberships: features
                    .iter()
                    .flat_map(|feature: &Feature| feature.memberships_of(&[work_item.id]))
                    .collect(),
                features,
                ..synced_floor_of(&[work_item])
            },
        )
    }

    #[test]
    fn a_feature_closed_at_its_source_has_no_card() {
        let feature_ids_with_a_card: Vec<i64> = floor_with_a_closed_feature()
            .feature_progresses
            .iter()
            .map(|feature_progress: &FeatureProgress| feature_progress.feature_id)
            .collect();
        assert_eq!(
            feature_ids_with_a_card,
            vec![OPEN_FEATURE_ID, FEATURE_WITHOUT_STATE_ID]
        );
    }

    #[test]
    fn a_work_item_does_not_name_a_feature_closed_at_its_source() {
        let floor_snapshot: FloorSnapshot = floor_with_a_closed_feature();
        assert_eq!(
            station_of_step(&floor_snapshot, "dev::doing").floor_work_items[0].feature_ids,
            vec![OPEN_FEATURE_ID, FEATURE_WITHOUT_STATE_ID]
        );
    }

    /// The progress of the only feature, which all the work items belong to.
    fn progress_with_members(
        floor_configuration: &FloorConfiguration,
        member_work_items: &[WorkItem],
    ) -> FeatureProgress {
        let feature: Feature = any_feature();
        let member_ids: Vec<i64> = member_work_items
            .iter()
            .map(|work_item: &WorkItem| work_item.id)
            .collect();
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            floor_configuration,
            &SyncedFloor {
                feature_memberships: feature.memberships_of(&member_ids),
                features: vec![feature],
                ..synced_floor_of(member_work_items)
            },
        );
        floor_snapshot.feature_progresses[0].clone()
    }

    #[test]
    fn a_spilled_member_counts_as_open_but_not_started() {
        let work_item_spilled_beside_dev: WorkItem = any_work_item().labelled(&["cat::dev"]);
        let feature_progress: FeatureProgress = progress_with_members(
            &floor_configuration_with_ore(),
            &[work_item_spilled_beside_dev],
        );
        assert_eq!(feature_progress.open_work_item_count, 1);
        assert_eq!(feature_progress.not_started_work_item_count, 1);
    }

    #[test]
    fn a_member_that_is_ore_counts_as_open_but_not_started() {
        let ore_work_item: WorkItem = any_work_item().labelled(&["cat::support"]);
        let feature_progress: FeatureProgress =
            progress_with_members(&floor_configuration_with_ore(), &[ore_work_item]);
        assert_eq!(feature_progress.open_work_item_count, 1);
        assert_eq!(feature_progress.not_started_work_item_count, 1);
    }

    #[test]
    fn a_member_closed_on_no_line_counts_neither_as_open_nor_as_released() {
        let work_item_closed_on_no_line: WorkItem = any_work_item()
            .labelled(&["cat::dev"])
            .closed_on(december(8));
        let feature_progress: FeatureProgress = progress_with_members(
            &floor_configuration_with_ore(),
            &[work_item_closed_on_no_line],
        );
        assert_eq!(feature_progress.open_work_item_count, 0);
        assert_eq!(feature_progress.released_work_item_count, 0);
    }

    #[test]
    fn a_parked_member_counts_as_open_but_not_started() {
        let parked_work_item: WorkItem = any_work_item().labelled(&["cat::dev", "dev::stale"]);
        let feature_progress: FeatureProgress = progress_with_members(
            &floor_configuration_with_parked_tanks(),
            &[parked_work_item],
        );
        assert_eq!(feature_progress.open_work_item_count, 1);
        assert_eq!(feature_progress.not_started_work_item_count, 1);
    }
}
