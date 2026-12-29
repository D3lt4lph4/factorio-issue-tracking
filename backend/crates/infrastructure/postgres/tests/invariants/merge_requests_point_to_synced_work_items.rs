use crate::checked_after_every_write::check_after_every_write;
use crate::small_synced_work_items::every_write_of_a_merge_request;
use crate::stored_rows::StoredRows;

#[tokio::test]
async fn every_merge_request_kept_is_of_a_work_item_that_is_kept() {
    check_after_every_write(
        "merge requests point to synced work items",
        &every_write_of_a_merge_request(),
        |stored_rows: &StoredRows| {
            for work_item_id in &stored_rows.work_item_ids_of_merge_requests {
                assert!(
                    stored_rows.work_item_ids.contains(work_item_id),
                    "a merge request is of a work item that is not kept\n{stored_rows:#?}"
                );
            }
            stored_rows.work_item_ids_of_merge_requests.len()
        },
    )
    .await;
}
