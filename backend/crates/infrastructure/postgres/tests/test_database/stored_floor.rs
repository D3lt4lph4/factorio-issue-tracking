//! What a database holds of GitLab, as the rules of the floor read it; used by the tests of what a save leaves there.

use factory_domain::computed::synced_floor::{SyncedFloor, synced_floor};
use factory_postgres::PgPool;
use factory_postgres::repositories::copy_of_gitlab::feature;
use factory_postgres::repositories::copy_of_gitlab::synced_work_item;

pub async fn stored_floor(database: &PgPool) -> SyncedFloor {
    synced_floor(
        synced_work_item::all(database).await.unwrap(),
        feature::all(database).await.unwrap(),
    )
}
