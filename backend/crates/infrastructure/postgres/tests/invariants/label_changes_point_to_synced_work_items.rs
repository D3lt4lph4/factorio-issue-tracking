use factory_domain::aggregates::synced_work_item::label_change::LabelChange;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::synced_floor::SyncedFloor;

use crate::checked_after_every_write::check_after_every_write;
use crate::small_synced_work_items::every_write_of_a_label_change;

#[tokio::test]
async fn every_label_change_kept_is_of_a_work_item_that_is_kept() {
    check_after_every_write(
        "label changes point to synced work items",
        &every_write_of_a_label_change(),
        |synced_floor: &SyncedFloor| {
            for label_change in &synced_floor.label_changes {
                assert_is_of_a_kept_work_item(synced_floor, label_change);
            }
            synced_floor.label_changes.len()
        },
    )
    .await;
}

fn assert_is_of_a_kept_work_item(synced_floor: &SyncedFloor, label_change: &LabelChange) {
    assert!(
        synced_floor
            .work_items
            .iter()
            .any(|work_item: &WorkItem| work_item.id == label_change.work_item_id),
        "a label change is of a work item that is not kept\n{synced_floor:#?}"
    );
}
