-- BACK UP THE DATABASE FIRST. This migration deletes rows, and nothing undoes it:
--     pg_dump --format=custom --file=before_0011.dump <the address of the database>
--
-- A merge request linked to several work items is held by each of them, as it was when that work item was last read. Until now
-- there was one row per merge request, with the last work item it was read with: the others had lost it.
--
-- What is deleted:
-- 1. The merge requests of no work item, with their reviewers. No part of the floor read them, and a sync writes none.
-- 2. Every row of `gitlab_scope_part`, which says up to when each group and project was read. A merge request that a work item
--    has lost comes back only when that work item is read again, so the next sync reads everything once. It takes as long as a
--    first sync.
-- Everything else is kept: the work items, the label changes, the features, the feature memberships, and every merge request of
-- a work item with its reviewers. The sync that follows adds label changes and removes none, so the history of a label that
-- GitLab has since deleted, which it no longer tells, stays too.

DELETE FROM merge_request WHERE work_item_id IS NULL;

ALTER TABLE merge_request_reviewer ADD COLUMN work_item_id BIGINT;
UPDATE merge_request_reviewer SET work_item_id = merge_request.work_item_id
    FROM merge_request WHERE merge_request.id = merge_request_reviewer.merge_request_id;
ALTER TABLE merge_request_reviewer DROP CONSTRAINT merge_request_reviewer_merge_request_id_fkey;
ALTER TABLE merge_request_reviewer DROP CONSTRAINT merge_request_reviewer_pkey;

ALTER TABLE merge_request DROP CONSTRAINT merge_request_pkey;
ALTER TABLE merge_request DROP CONSTRAINT merge_request_repository_iid_key;
ALTER TABLE merge_request DROP CONSTRAINT merge_request_work_item_id_fkey;
DROP INDEX merge_request_work_item;  -- the primary key serves for it: it starts with the work item

ALTER TABLE merge_request ADD PRIMARY KEY (work_item_id, id);
ALTER TABLE merge_request ADD UNIQUE (work_item_id, repository, iid);
ALTER TABLE merge_request ADD FOREIGN KEY (work_item_id) REFERENCES work_item (id) ON DELETE CASCADE;

-- Fails, and with it the whole migration, if a reviewer got no work item.
ALTER TABLE merge_request_reviewer ADD PRIMARY KEY (work_item_id, merge_request_id, username);
ALTER TABLE merge_request_reviewer ADD FOREIGN KEY (work_item_id, merge_request_id)
    REFERENCES merge_request (work_item_id, id) ON DELETE CASCADE;

DELETE FROM gitlab_scope_part;
