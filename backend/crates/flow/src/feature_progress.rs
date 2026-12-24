//! Per feature: how many member items are released, how many are still open (and of those, not started), and where it is stuck.
//! Stored items, parked items and items on no line count as open and not started; they never make a feature stuck.

use factory_domain::feature::Feature;
use serde::Serialize;
use ts_rs::TS;

use crate::item_position::ItemPosition;
use crate::line_floor::LineFloor;
use crate::line_floor::floor_item::FloorItem;
use crate::line_floor::item_age::{AgeTone, ItemAge};
use crate::positioned_work_item::PositionedWorkItem;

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
    pub step_label: String,
}

/// One per feature, in the order given.
pub fn feature_progresses<'a>(
    features: impl Iterator<Item = &'a Feature>,
    line_floors: &[LineFloor],
    positioned_work_items: &[PositionedWorkItem],
) -> Vec<FeatureProgress> {
    features
        .map(|feature| {
            let member_work_items: Vec<&PositionedWorkItem> = positioned_work_items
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
                released_work_item_count: released_member_count(&member_work_items),
                open_work_item_count: open_member_count(&member_work_items),
                not_started_work_item_count: not_started_member_count(&member_work_items),
                stuck_at: stuck_at(feature.id, line_floors),
            }
        })
        .collect()
}

fn released_member_count(member_work_items: &[&PositionedWorkItem]) -> u32 {
    member_work_items
        .iter()
        .filter(|member_work_item| member_work_item.released_from_line_index.is_some())
        .count() as u32
}

/// An open member standing in an exit left its line: it no longer counts.
fn open_member_count(member_work_items: &[&PositionedWorkItem]) -> u32 {
    let at_step_member_count = member_work_items
        .iter()
        .filter(|member_work_item| {
            matches!(
                member_work_item.open_item_position(),
                Some(ItemPosition::AtStep { .. })
            )
        })
        .count() as u32;
    at_step_member_count + not_started_member_count(member_work_items)
}

/// A member set aside in a parked tank is not started for its feature, like one on no line, whatever step it was at.
fn not_started_member_count(member_work_items: &[&PositionedWorkItem]) -> u32 {
    member_work_items
        .iter()
        .filter(|member_work_item| {
            matches!(
                member_work_item.open_item_position(),
                Some(
                    ItemPosition::InStorage { .. }
                        | ItemPosition::Parked { .. }
                        | ItemPosition::OffFloor
                )
            )
        })
        .count() as u32
}

/// A member of a feature at a step of a line.
struct MemberAtStep<'a> {
    line_key: &'a str,
    step_label: &'a str,
    floor_item: &'a FloorItem,
}

impl MemberAtStep<'_> {
    fn times_expected(&self) -> f64 {
        let item_age = ItemAge {
            days_in_step: self.floor_item.days_in_step,
            expected_days: self.floor_item.expected_days,
        };
        item_age.times_expected()
    }
}

/// The step of the member the most times over its expected time, the first of equals; `None` when no member is beyond twice its
/// expected time.
fn stuck_at(feature_id: i64, line_floors: &[LineFloor]) -> Option<StuckAt> {
    let members_at_steps = members_at_steps(feature_id, line_floors);
    let is_stuck = members_at_steps
        .iter()
        .any(|member_at_step| member_at_step.floor_item.age_tone == AgeTone::Beyond);
    if !is_stuck {
        return None;
    }
    let worst_member_at_step =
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
        step_label: worst_member_at_step.step_label.to_string(),
    })
}

/// Line by line and step by step, in the order of the configuration.
fn members_at_steps(feature_id: i64, line_floors: &[LineFloor]) -> Vec<MemberAtStep<'_>> {
    let mut members_at_steps = Vec::new();
    for line_floor in line_floors {
        for station_floor in &line_floor.station_floors {
            for floor_item in &station_floor.floor_items {
                if floor_item.feature_ids.contains(&feature_id) {
                    members_at_steps.push(MemberAtStep {
                        line_key: &line_floor.key,
                        step_label: &station_floor.step_label,
                        floor_item,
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
    use crate::floor_snapshot::floor_snapshot;
    use crate::floor_snapshot_fixtures::{categorised, closed, parking, snapshot_with};
    use crate::snapshot_period::SnapshotPeriod;
    use crate::test_fixtures::{
        added, december, ends, everything_until, factory, line, step, with_storage, work_item,
    };
    use factory_domain::factory::Factory;
    use factory_domain::feature::FeatureState;
    use factory_domain::feature_membership::FeatureMembership;
    use factory_domain::label_change::LabelChange;
    use factory_domain::synced_factory::SyncedFactory;
    use factory_domain::work_item::WorkItem;

    /// The line `dev`: a storage, then doing (4 days expected), review (2 days) and test (3 days).
    fn dev_factory() -> Factory {
        factory(vec![with_storage(
            line(
                "dev",
                vec![
                    step("dev::doing", 1, 4.0),
                    step("dev::review", 1, 2.0),
                    step("dev::test", 1, 3.0),
                ],
                ends(),
            ),
            "dev::backlog",
            None,
        )])
    }

    struct Member {
        work_item: WorkItem,
        label_changes: Vec<LabelChange>,
        feature_ids: Vec<i64>,
    }

    fn member(work_item: WorkItem, feature_ids: &[i64]) -> Member {
        Member {
            work_item,
            label_changes: vec![],
            feature_ids: feature_ids.to_vec(),
        }
    }

    /// At that step since that day of December.
    fn at_step_since(id: i64, step_label: &str, day: u32, feature_ids: &[i64]) -> Member {
        Member {
            label_changes: vec![added(id, step_label, december(day))],
            ..member(work_item(id, &[step_label]), feature_ids)
        }
    }

    fn stored(id: i64, feature_ids: &[i64]) -> Member {
        member(work_item(id, &["dev::backlog"]), feature_ids)
    }

    fn on_no_line(id: i64, feature_ids: &[i64]) -> Member {
        member(work_item(id, &[]), feature_ids)
    }

    fn released(id: i64, feature_ids: &[i64]) -> Member {
        let mut work_item = work_item(id, &["dev::test"]);
        work_item.state = "closed".to_string();
        work_item.closed_at = Some(december(10));
        member(work_item, feature_ids)
    }

    /// As they stand on Monday 28 December.
    fn members_on_the_floor() -> Vec<Member> {
        vec![
            // Feature 1: beyond (11 days of 4) at doing, worse ratio (6 of 2) at review.
            at_step_since(1, "dev::doing", 11, &[1]),
            at_step_since(2, "dev::doing", 25, &[2]),
            at_step_since(3, "dev::review", 18, &[1, 2]),
            // Feature 3: 5 days of 3, more than expected but not twice.
            at_step_since(4, "dev::test", 21, &[3]),
            stored(5, &[4]),
            stored(6, &[1, 4]),
        ]
    }

    /// The progress of one feature with the members on the floor and these others.
    fn progress_of(feature_id: i64, other_members: Vec<Member>) -> FeatureProgress {
        let feature = Feature {
            id: feature_id,
            source_ref: feature_id.to_string(),
            title: format!("Feature {feature_id}"),
            web_url: None,
            state: None,
            synced_at: december(7),
        };
        let mut synced_factory = SyncedFactory {
            features: vec![feature],
            ..SyncedFactory::default()
        };
        for member in members_on_the_floor().into_iter().chain(other_members) {
            for feature_id in member.feature_ids {
                synced_factory.feature_memberships.push(FeatureMembership {
                    work_item_id: member.work_item.id,
                    feature_id,
                });
            }
            synced_factory.label_changes.extend(member.label_changes);
            synced_factory.work_items.push(member.work_item);
        }
        let floor_snapshot = floor_snapshot(
            &dev_factory(),
            &synced_factory,
            &everything_until(december(28)),
        );
        floor_snapshot.feature_progresses[0].clone()
    }

    #[test]
    fn stored_members_are_open_and_not_started_but_never_stuck() {
        let progress = progress_of(4, vec![]);
        assert_eq!(
            (
                progress.open_work_item_count,
                progress.not_started_work_item_count
            ),
            (2, 2)
        );
        assert_eq!(progress.stuck_at, None);
        let progress = progress_of(1, vec![]);
        assert_eq!(
            (
                progress.open_work_item_count,
                progress.not_started_work_item_count
            ),
            (3, 1)
        );
    }

    #[test]
    fn stuck_where_the_worst_member_is() {
        let released_members = (11..14).map(|id| released(id, &[1])).collect();
        let progress = progress_of(1, released_members);
        assert_eq!(progress.released_work_item_count, 3);
        assert_eq!(progress.open_work_item_count, 3);
        assert_eq!(
            progress.stuck_at,
            Some(StuckAt {
                line_key: "dev".to_string(),
                step_label: "dev::review".to_string()
            })
        );
    }

    #[test]
    fn a_feature_is_stuck_at_the_first_of_two_members_equally_late() {
        // 12 days of 4, then 9 days of 3.
        let members = vec![
            at_step_since(21, "dev::doing", 10, &[5]),
            at_step_since(22, "dev::test", 15, &[5]),
        ];
        assert_eq!(
            progress_of(5, members).stuck_at.unwrap().step_label,
            "dev::doing"
        );
    }

    #[test]
    fn up_to_twice_is_not_stuck() {
        let progress = progress_of(3, vec![]);
        assert_eq!(progress.open_work_item_count, 1);
        assert_eq!(progress.released_work_item_count, 0);
        assert_eq!(progress.stuck_at, None);
    }

    #[test]
    fn members_on_no_line_are_open_and_not_started() {
        // Feature 4 has two stored members; three more are on no line. Feature 9 has only strays.
        let strays = (31..34).map(|id| on_no_line(id, &[4])).collect();
        let progress = progress_of(4, strays);
        assert_eq!(
            (
                progress.open_work_item_count,
                progress.not_started_work_item_count
            ),
            (5, 5)
        );
        let progress = progress_of(9, vec![on_no_line(41, &[9]), on_no_line(42, &[9])]);
        assert_eq!(
            (
                progress.open_work_item_count,
                progress.not_started_work_item_count
            ),
            (2, 2)
        );
        assert_eq!(progress.stuck_at, None);
    }

    #[test]
    fn feature_without_members_on_the_floor() {
        let progress = progress_of(9, vec![released(51, &[9]), released(52, &[9])]);
        assert_eq!(
            (
                progress.released_work_item_count,
                progress.open_work_item_count,
                progress.stuck_at
            ),
            (2, 0, None)
        );
    }

    #[test]
    fn a_feature_closed_at_its_source_has_no_card_and_is_not_named_on_the_items() {
        let feature = |id: i64, state| Feature {
            id,
            source_ref: id.to_string(),
            title: format!("Feature {id}"),
            web_url: None,
            state,
            synced_at: december(7),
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
        let work_items = [work_item(9, &["dev::doing"])];
        let floor = snapshot_with(&work_items, &[], &[], &features, &memberships, None);
        assert_eq!(
            floor
                .feature_progresses
                .iter()
                .map(|card| card.feature_id)
                .collect::<Vec<_>>(),
            vec![1, 3]
        );
        assert_eq!(
            floor.line_floors[1].station_floors[0].floor_items[0].feature_ids,
            vec![1, 3]
        );
    }

    #[test]
    fn a_feature_counts_its_open_items_on_no_line_spilled_or_ore_as_not_started() {
        let features = [Feature {
            id: 7,
            source_ref: "7".to_string(),
            title: "Billing".to_string(),
            web_url: None,
            state: None,
            synced_at: december(7),
        }];
        let work_items = [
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
        let floor = floor_snapshot(
            &categorised(),
            &SyncedFactory {
                work_items: work_items.to_vec(),
                features: features.to_vec(),
                feature_memberships: memberships.to_vec(),
                ..SyncedFactory::default()
            },
            &SnapshotPeriod {
                now: december(11),
                released_since: None,
            },
        );
        let card = &floor.feature_progresses[0];
        assert_eq!(
            (
                card.released_work_item_count,
                card.open_work_item_count,
                card.not_started_work_item_count
            ),
            (0, 3, 2)
        );
    }

    #[test]
    fn a_feature_counts_its_parked_items_as_open_and_not_started() {
        let features = [Feature {
            id: 7,
            source_ref: "7".to_string(),
            title: "Billing".to_string(),
            web_url: None,
            state: None,
            synced_at: december(7),
        }];
        let work_items = [
            work_item(1, &["cat::dev", "dev::doing"]),
            work_item(2, &["cat::dev", "dev::stale"]),
        ];
        let memberships: Vec<FeatureMembership> = (1..=2)
            .map(|work_item_id| FeatureMembership {
                work_item_id,
                feature_id: 7,
            })
            .collect();
        let floor = floor_snapshot(
            &parking(),
            &SyncedFactory {
                work_items: work_items.to_vec(),
                features: features.to_vec(),
                feature_memberships: memberships.to_vec(),
                ..SyncedFactory::default()
            },
            &SnapshotPeriod {
                now: december(11),
                released_since: None,
            },
        );
        let card = &floor.feature_progresses[0];
        assert_eq!(
            (card.open_work_item_count, card.not_started_work_item_count),
            (2, 1)
        );
    }
}
