//! The invariants of the model (`model/model.toml`) about the copy of GitLab, one per file, each checked in Postgres
//! after every write of every short sequence of writes, those that the database refuses included.
//! A label change, a merge request and a feature membership belong to a kept work item by the shape of `SyncedWorkItem`, which
//! holds them; the tables could still hold one alone, and three of these tests say that they never do.
//! It must not contain hand-picked cases, and what a sync saves is saved by the command the sync calls.
//! Each test fails unless `TEST_DATABASE_URL` names a Postgres server (see `test_database`).

mod checked_after_every_write;
#[path = "../../../../domain/tests/invariants/every_sequence.rs"]
mod every_sequence;
mod feature_memberships_point_to_synced_features;
mod feature_memberships_point_to_synced_work_items;
mod floor_write;
mod label_changes_point_to_synced_work_items;
mod merge_requests_point_to_synced_work_items;
mod small_feature_membership_writes;
mod small_synced_work_items;
mod stored_rows;
#[path = "../test_database/test_database.rs"]
mod test_database;
