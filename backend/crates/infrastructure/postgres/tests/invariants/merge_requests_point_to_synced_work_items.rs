use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::synced_floor::SyncedFloor;

use crate::checked_after_every_write::check_after_every_write;
use crate::small_synced_work_items::every_write_of_a_merge_request;

#[tokio::test]
async fn every_merge_request_kept_is_linked_to_a_work_item_that_is_kept_or_to_none() {
    check_after_every_write(
        "merge requests point to synced work items",
        &every_write_of_a_merge_request(),
        |synced_floor: &SyncedFloor| {
            let linked_work_item_ids: Vec<i64> = synced_floor
                .merge_requests
                .iter()
                .filter_map(|merge_request: &MergeRequest| merge_request.work_item_id)
                .collect();
            for work_item_id in &linked_work_item_ids {
                assert_is_kept(synced_floor, *work_item_id);
            }
            linked_work_item_ids.len()
        },
    )
    .await;
}

fn assert_is_kept(synced_floor: &SyncedFloor, linked_work_item_id: i64) {
    assert!(
        synced_floor
            .work_items
            .iter()
            .any(|work_item: &WorkItem| work_item.id == linked_work_item_id),
        "a merge request is linked to a work item that is not kept\n{synced_floor:#?}"
    );
}
