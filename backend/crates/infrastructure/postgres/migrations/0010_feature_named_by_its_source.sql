-- A feature is named by its id at its source, a text: the id of the epic, the whole label, or the id of the parent. Until now
-- the database gave each one a number, and a membership held that number.
-- Every feature and every membership is kept. `source_ref` was never empty and never twice the same, and a membership always
-- held the number of a kept feature, so each row has exactly one new id.

ALTER TABLE feature_membership ADD COLUMN id_at_source TEXT;
UPDATE feature_membership SET id_at_source = feature.source_ref
    FROM feature WHERE feature.id = feature_membership.feature_id;
-- Its primary key, its reference to `feature` and its index go with the column.
ALTER TABLE feature_membership DROP COLUMN feature_id;
ALTER TABLE feature_membership RENAME COLUMN id_at_source TO feature_id;

-- The number stays, and only says in which order the features were first saved: the order of their cards.
ALTER TABLE feature DROP CONSTRAINT feature_pkey;
ALTER TABLE feature RENAME COLUMN id TO first_saved_rank;
ALTER SEQUENCE feature_id_seq RENAME TO feature_first_saved_rank_seq;
ALTER TABLE feature ADD CONSTRAINT feature_first_saved_rank_key UNIQUE (first_saved_rank);
ALTER TABLE feature DROP CONSTRAINT feature_source_ref_key;
ALTER TABLE feature RENAME COLUMN source_ref TO id;
ALTER TABLE feature ADD PRIMARY KEY (id);

-- Fails, and with it the whole migration, if a membership got no id.
ALTER TABLE feature_membership ADD PRIMARY KEY (work_item_id, feature_id);
ALTER TABLE feature_membership ADD FOREIGN KEY (feature_id) REFERENCES feature (id) ON DELETE CASCADE;
CREATE INDEX feature_membership_feature ON feature_membership (feature_id);
