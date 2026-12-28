-- sync_run: one run of the sync from GitLab into the database, with how it ended.
CREATE TABLE sync_run (
    id                    BIGSERIAL PRIMARY KEY,
    started_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at           TIMESTAMPTZ,
    state                 TEXT        NOT NULL DEFAULT 'running' CHECK (state IN ('running', 'succeeded', 'failed')),
    error_message         TEXT,
    work_items_synced     INTEGER,
    label_changes_synced  INTEGER,
    merge_requests_synced INTEGER
);
-- At most one run is running: a second start fails on this index instead of racing.
CREATE UNIQUE INDEX sync_run_one_running ON sync_run ((true)) WHERE state = 'running';
