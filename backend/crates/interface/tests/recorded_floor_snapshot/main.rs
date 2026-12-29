//! The whole floor snapshot of one floor that uses every feature of the product, compared with a recorded file.

#[path = "../recorded/recorded_text.rs"]
mod recorded_text;
mod rich_floor_plan;
mod rich_work_items;
mod work_item_with_history;

use crate::work_item_with_history::WorkItemWithHistory;
use factory_domain::computed::served_floor::floor_snapshot::FloorSnapshot;
use std::path::Path;
use std::path::PathBuf;

use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use factory_domain::aggregates::synced_work_item::label_change::LabelChange;
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::served_floor::floor_snapshot::floor_snapshot;
use factory_domain::computed::served_floor::snapshot_period::SnapshotPeriod;
use factory_domain::computed::synced_floor::SyncedFloor;
use factory_interface::http::body::floor_snapshot_json::FloorSnapshotJson;

use crate::recorded_text::assert_matches_recorded_file;
use crate::rich_floor_plan::{rich_features, rich_floor_plan};
use crate::rich_work_items::{merge_request_without_work_item, rich_work_items};
use crate::work_item_with_history::now;

#[test]
fn the_floor_snapshot_of_the_rich_floor_configuration_is_the_recorded_one() {
    let work_items_with_history: Vec<WorkItemWithHistory> = rich_work_items();
    let work_items: Vec<WorkItem> = work_items_with_history
        .iter()
        .map(|work_item_with_history: &WorkItemWithHistory| {
            work_item_with_history.work_item.clone()
        })
        .collect();
    let label_changes: Vec<LabelChange> = work_items_with_history
        .iter()
        .flat_map(|work_item_with_history: &WorkItemWithHistory| {
            work_item_with_history.label_changes.clone()
        })
        .collect();
    let mut merge_requests: Vec<MergeRequest> = work_items_with_history
        .iter()
        .flat_map(|work_item_with_history: &WorkItemWithHistory| {
            work_item_with_history.merge_requests.clone()
        })
        .collect();
    merge_requests.push(merge_request_without_work_item());
    let feature_memberships: Vec<FeatureMembership> = work_items_with_history
        .iter()
        .flat_map(|work_item_with_history: &WorkItemWithHistory| {
            work_item_with_history.feature_memberships()
        })
        .collect();

    let synced_floor: SyncedFloor = SyncedFloor {
        work_items,
        label_changes,
        merge_requests,
        features: rich_features(),
        feature_memberships,
    };
    let snapshot_period: SnapshotPeriod = SnapshotPeriod {
        now: now(),
        released_since: None,
    };

    let floor_snapshot: FloorSnapshot =
        floor_snapshot(&rich_floor_plan(), &synced_floor, &snapshot_period);

    let recorded_file: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/recorded/rich_floor_snapshot.json");
    let floor_snapshot_json: String =
        serde_json::to_string_pretty(&FloorSnapshotJson::from(floor_snapshot)).unwrap() + "\n";
    assert_matches_recorded_file(&recorded_file, &floor_snapshot_json);
}
