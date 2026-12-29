use crate::checked_after_every_write::check_after_every_write;
use crate::small_synced_work_items::every_write_of_a_label_change;
use crate::stored_rows::StoredRows;

#[tokio::test]
async fn every_label_change_kept_is_of_a_work_item_that_is_kept() {
    check_after_every_write(
        "label changes point to synced work items",
        &every_write_of_a_label_change(),
        |stored_rows: &StoredRows| {
            for work_item_id in &stored_rows.work_item_ids_of_label_changes {
                assert!(
                    stored_rows.work_item_ids.contains(work_item_id),
                    "a label change is of a work item that is not kept\n{stored_rows:#?}"
                );
            }
            stored_rows.work_item_ids_of_label_changes.len()
        },
    )
    .await;
}
