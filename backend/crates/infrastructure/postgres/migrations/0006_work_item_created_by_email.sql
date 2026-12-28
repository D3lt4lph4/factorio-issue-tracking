-- Whether the work item was created from an e-mail a client sent to the support address.
ALTER TABLE work_item ADD COLUMN created_by_email BOOLEAN NOT NULL DEFAULT false;
-- The column is read from GitLab: the past runs are forgotten so the next sync reads every work item again.
DELETE FROM sync_run;
