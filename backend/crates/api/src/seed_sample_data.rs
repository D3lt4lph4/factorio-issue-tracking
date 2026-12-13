use chrono::{DateTime, Utc};
use factory_domain::factory::Factory;
use factory_store::{PgPool, StoreError, synced_work_item, work_item};

/// Fills an empty database with the made-up floor; does nothing when it holds a work item.
/// Returns how many work items it saved.
pub async fn seed_sample_data(
    database: &PgPool,
    factory: &Factory,
    now: DateTime<Utc>,
) -> Result<usize, StoreError> {
    if work_item::count(database).await? > 0 {
        return Ok(0);
    }
    let items = factory_sample::sample_work_items(factory, now);
    for item in &items {
        synced_work_item::save(database, item).await?;
    }
    Ok(items.len())
}
