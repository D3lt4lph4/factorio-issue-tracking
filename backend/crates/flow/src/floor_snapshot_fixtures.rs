//! Factories of two or three lines and the floor snapshots of a few work items on them, for the unit tests.

use chrono::{DateTime, Utc};
use factory_domain::factory::Factory;
use factory_domain::feature::Feature;
use factory_domain::feature_membership::FeatureMembership;
use factory_domain::label_change::LabelChange;
use factory_domain::merge_request::MergeRequest;
use factory_domain::synced_factory::SyncedFactory;
use factory_domain::work_item::WorkItem;

use crate::floor_snapshot::{FloorSnapshot, floor_snapshot};
use crate::line_floor::floor_item::FloorItem;
use crate::snapshot_period::SnapshotPeriod;
use crate::test_fixtures::{
    december, ends, factory, feeds, line, review_step, step, with_category, with_exit, with_parked,
    with_storage, work_item,
};

/// spec (one step, 1 place) feeds dev (storage of capacity 2; doing: 1 place, review: 1 place, requires merge request and reviewer).
pub fn factory_under_test() -> Factory {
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

pub fn snapshot(
    work_items: &[WorkItem],
    label_changes: &[LabelChange],
    merge_requests: &[MergeRequest],
) -> FloorSnapshot {
    snapshot_with(work_items, label_changes, merge_requests, &[], &[], None)
}

pub fn snapshot_with(
    work_items: &[WorkItem],
    label_changes: &[LabelChange],
    merge_requests: &[MergeRequest],
    features: &[Feature],
    memberships: &[FeatureMembership],
    released_since: Option<DateTime<Utc>>,
) -> FloorSnapshot {
    floor_snapshot(
        &factory_under_test(),
        &SyncedFactory {
            work_items: work_items.to_vec(),
            label_changes: label_changes.to_vec(),
            merge_requests: merge_requests.to_vec(),
            features: features.to_vec(),
            feature_memberships: memberships.to_vec(),
        },
        &SnapshotPeriod {
            now: december(11),
            released_since,
        },
    )
}

pub fn closed(id: i64, labels: &[&str], closed_on: u32) -> WorkItem {
    let mut work_item = work_item(id, labels);
    work_item.state = "closed".to_string();
    work_item.closed_at = Some(december(closed_on));
    work_item
}

/// spec (category `cat::spec`) feeds dev (category `cat::dev`, with a storage); `ops` has no category. The ore is shown.
pub fn categorised() -> Factory {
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

pub fn snapshot_of(factory: &Factory, work_items: &[WorkItem]) -> FloorSnapshot {
    floor_snapshot(
        factory,
        &SyncedFactory {
            work_items: work_items.to_vec(),
            ..SyncedFactory::default()
        },
        &SnapshotPeriod {
            now: december(11),
            released_since: None,
        },
    )
}

pub fn ids(floor_items: &[FloorItem]) -> Vec<i64> {
    floor_items
        .iter()
        .map(|floor_item| floor_item.work_item_id)
        .collect()
}

pub fn spilled(floor: &FloorSnapshot, line: usize) -> Vec<i64> {
    floor.line_floors[line]
        .spilled_items
        .iter()
        .map(|stray_item| stray_item.work_item_id)
        .collect()
}

/// `categorised`, whose line dev parks `dev::stale`, then `waiting::client`.
pub fn parking() -> Factory {
    let mut factory = categorised();
    factory.lines[1] = with_parked(
        with_parked(factory.lines[1].clone(), "dev::stale"),
        "waiting::client",
    );
    factory
}
