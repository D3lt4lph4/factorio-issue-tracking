-- floor_configuration: each floor configuration saved, as written; the newest is the one in force, the earlier ones are its history.
CREATE TABLE floor_configuration (
    id       BIGSERIAL PRIMARY KEY,
    saved_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- JSON, not JSONB, which would not keep the order of the lines and of the clients.
    document JSON        NOT NULL
);
