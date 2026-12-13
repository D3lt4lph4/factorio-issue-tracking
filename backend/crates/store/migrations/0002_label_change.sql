-- label_change: one label added to or removed from a work item at a point in time; the history of its path on the lines.
CREATE TABLE label_change (
    id             BIGSERIAL PRIMARY KEY,
    work_item_id   BIGINT      NOT NULL REFERENCES work_item (id) ON DELETE CASCADE,
    label          TEXT        NOT NULL,
    action         TEXT        NOT NULL CHECK (action IN ('added', 'removed')),
    changed_at     TIMESTAMPTZ NOT NULL,
    gitlab_event_id BIGINT     UNIQUE                -- GitLab id of the label event, to avoid duplicates
);
CREATE INDEX label_change_work_item ON label_change (work_item_id, changed_at);
CREATE INDEX label_change_label ON label_change (label, changed_at);
