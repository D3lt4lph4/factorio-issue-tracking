use chrono::{DateTime, Utc};
use factory_domain::factory::Factory;
use factory_store::{PgPool, StoreError, synced_work_item, work_item};

/// Fills an empty database with the made-up floor; does nothing when it holds a work item.
/// Returns how many work items it saved.
pub async fn seed_sample_work_items(
    database: &PgPool,
    factory: &Factory,
    now: DateTime<Utc>,
) -> Result<usize, StoreError> {
    if work_item::count(database).await? > 0 {
        return Ok(0);
    }
    let synced_work_items = factory_sample::sample_work_items(factory, now);
    for synced_work_item in &synced_work_items {
        synced_work_item::save(database, synced_work_item).await?;
    }
    Ok(synced_work_items.len())
}
