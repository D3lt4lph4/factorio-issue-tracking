-- sync_run: one run of the sync from GitLab into the database, with how it ended.
CREATE TABLE sync_run (
    id                BIGSERIAL PRIMARY KEY,
    started_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at       TIMESTAMPTZ,
    outcome           TEXT        NOT NULL DEFAULT 'running' CHECK (outcome IN ('running', 'succeeded', 'failed')),
    error_message     TEXT,
    work_items_synced INTEGER
);
