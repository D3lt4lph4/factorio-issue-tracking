-- merge_request: a GitLab merge request as last synced, optionally linked to a work item.
CREATE TABLE merge_request (
    id            BIGINT PRIMARY KEY,                -- GitLab global id
    iid           BIGINT      NOT NULL,              -- id within the repository
    repository    TEXT        NOT NULL,              -- GitLab project path of the repository
    work_item_id  BIGINT      REFERENCES work_item (id) ON DELETE SET NULL,
    title         TEXT        NOT NULL,
    state         TEXT        NOT NULL,              -- opened | merged | closed
    web_url       TEXT        NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL,
    updated_at    TIMESTAMPTZ NOT NULL,
    merged_at     TIMESTAMPTZ,
    synced_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (repository, iid)
);
CREATE INDEX merge_request_work_item ON merge_request (work_item_id);

-- merge_request_reviewer: one reviewer assigned to a merge request.
CREATE TABLE merge_request_reviewer (
    merge_request_id BIGINT NOT NULL REFERENCES merge_request (id) ON DELETE CASCADE,
    username         TEXT   NOT NULL,
    PRIMARY KEY (merge_request_id, username)
);
