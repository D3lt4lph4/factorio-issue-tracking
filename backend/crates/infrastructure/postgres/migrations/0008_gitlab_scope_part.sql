-- gitlab_scope_part: each GitLab group or project a sync has read to its end, with when that sync started; the next sync asks it only for
-- what changed since, and asks one that is not here for everything.
-- Empty at first: the runs before this table did not say what they read, so the first sync after it reads everything once.
CREATE TABLE gitlab_scope_part (
    kind         TEXT        NOT NULL CHECK (kind IN ('group', 'project')),
    path         TEXT        NOT NULL,
    last_read_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (kind, path)
);
