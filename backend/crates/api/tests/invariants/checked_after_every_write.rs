use factory_domain::computed::synced_floor::SyncedFloor;
use factory_postgres::{PgPool, synced_floor};

use crate::every_sequence::every_sequence_of_lengths;
use crate::floor_write::{FloorWrite, WriteOutcome};
use crate::test_database::TestDatabase;

const LONGEST_SEQUENCE: usize = 2;

/// Checks an invariant after every write of every short sequence of these writes, each sequence starting from an empty
/// floor, and prints on how many (shown by `cargo test -- --nocapture`). `check_invariant` panics on a counterexample and
/// returns how many cases it checked. Fails when no case was checked: the invariant would then hold of nothing. Fails too
/// when no write was refused: the writes would then hold nothing for the database to keep out.
pub async fn check_after_every_write(
    invariant: &str,
    floor_writes: &[FloorWrite],
    check_invariant: impl Fn(&SyncedFloor) -> usize,
) {
    let Some(test_database): Option<TestDatabase> = TestDatabase::create().await else {
        return;
    };
    let database: &PgPool = &test_database.pool;
    let mut kept_write_count: usize = 0;
    let mut refused_write_count: usize = 0;
    let mut checked_case_count: usize = 0;
    for write_sequence in every_sequence_of_lengths(floor_writes, 1, LONGEST_SEQUENCE) {
        empty_the_floor(database).await;
        for floor_write in &write_sequence {
            match floor_write.attempt(database).await {
                WriteOutcome::Kept => kept_write_count += 1,
                WriteOutcome::RefusedForReference => refused_write_count += 1,
            }
            let synced_floor: SyncedFloor = synced_floor::load(database).await.unwrap();
            checked_case_count += check_invariant(&synced_floor);
        }
    }
    println!(
        "{invariant}: {kept_write_count} writes kept, {refused_write_count} refused, {checked_case_count} cases checked"
    );
    assert!(refused_write_count > 0, "no write was refused");
    assert!(checked_case_count > 0, "no case was checked");
    test_database.drop_schema().await;
}

/// The ids of the features start again from 1.
async fn empty_the_floor(database: &PgPool) {
    sqlx::query(
        "TRUNCATE feature_membership, feature, merge_request, label_change, work_item
         RESTART IDENTITY CASCADE",
    )
    .execute(database)
    .await
    .unwrap();
}
