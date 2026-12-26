-- The three counts of a succeeded sync run, named as counts like everywhere else.
ALTER TABLE sync_run RENAME COLUMN work_items_synced TO work_item_count;
ALTER TABLE sync_run RENAME COLUMN label_changes_synced TO label_change_count;
ALTER TABLE sync_run RENAME COLUMN merge_requests_synced TO merge_request_count;
