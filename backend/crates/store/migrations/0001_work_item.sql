-- work_item: a GitLab issue, task or similar item as last synced, with its current labels.
CREATE TABLE work_item (
    id            BIGINT PRIMARY KEY,                -- GitLab global id
    iid           BIGINT      NOT NULL,              -- id within the project
    project_path  TEXT        NOT NULL,
    title         TEXT        NOT NULL,
    description   TEXT,
    state         TEXT        NOT NULL,              -- opened | closed
    web_url       TEXT        NOT NULL,
    assignees     TEXT[]      NOT NULL DEFAULT '{}', -- usernames
    iteration_title      TEXT,                   -- the iteration (time box) the item is planned in, if any
    iteration_start_date DATE,
    iteration_due_date   DATE,                   -- stands in for a missing due_date
    start_date    DATE,
    due_date      DATE,
    created_at    TIMESTAMPTZ NOT NULL,
    updated_at    TIMESTAMPTZ NOT NULL,
    closed_at     TIMESTAMPTZ,
    labels        TEXT[]      NOT NULL DEFAULT '{}', -- all labels the work item has now
    synced_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (project_path, iid)
);
CREATE INDEX work_item_state ON work_item (state);
CREATE INDEX work_item_labels ON work_item USING GIN (labels);
