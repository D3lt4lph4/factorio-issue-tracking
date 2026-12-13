-- feature: a group of work items across lines, found through the configured feature source (epic, label prefix or parent).
CREATE TABLE feature (
    id          BIGSERIAL PRIMARY KEY,
    source_ref  TEXT        NOT NULL UNIQUE,         -- epic id, full label or parent id at the source
    title       TEXT        NOT NULL,
    web_url     TEXT,
    state       TEXT,
    synced_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- feature_membership: which work items belong to which feature.
CREATE TABLE feature_membership (
    work_item_id BIGINT NOT NULL REFERENCES work_item (id) ON DELETE CASCADE,
    feature_id   BIGINT NOT NULL REFERENCES feature (id) ON DELETE CASCADE,
    PRIMARY KEY (work_item_id, feature_id)
);
CREATE INDEX feature_membership_feature ON feature_membership (feature_id);
