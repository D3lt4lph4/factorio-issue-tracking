use factory_domain::aggregates::feature::Feature;
use factory_domain::computed::copying_from_gitlab::features_once_saved::features_once_saved;
use factory_domain::computed::floor_plan::FloorPlan;

use crate::ports::machine::clock::Clock;
use crate::ports::repositories::copy_of_gitlab_transaction::CopyOfGitlabTransaction;
use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::synced_work_item_repository::SyncedWorkItemRepository;
use crate::ports::sample_work_items::{MadeUpFloor, SampleWorkItems};

/// Where the made-up work items come from, where they are saved, and the moment they are made up for.
pub struct PortsOfSampleWorkItems<'a> {
    pub sample_work_items: &'a dyn SampleWorkItems,
    pub synced_work_items: &'a dyn SyncedWorkItemRepository,
    pub clock: &'a dyn Clock,
}

/// Fills an empty database with the made-up floor of this configuration, whole or not at all; saves nothing when it holds
/// a work item.
/// Returns how many work items it saved.
pub async fn fill_with_sample_work_items(
    ports_of_sample_work_items: PortsOfSampleWorkItems<'_>,
    floor_plan: &FloorPlan,
) -> Result<usize, RepositoryError> {
    let PortsOfSampleWorkItems {
        sample_work_items,
        synced_work_items: synced_work_item_repository,
        clock,
    }: PortsOfSampleWorkItems<'_> = ports_of_sample_work_items;
    let MadeUpFloor {
        synced_work_items: made_up_work_items,
        features: made_up_features,
    }: MadeUpFloor = sample_work_items.made_up_for(floor_plan, clock.now());
    let made_up_feature_ids: Vec<&str> = made_up_features
        .iter()
        .map(|made_up_feature: &Feature| made_up_feature.id.as_str())
        .collect();
    let mut transaction: Box<dyn CopyOfGitlabTransaction + '_> =
        synced_work_item_repository.begin_transaction().await?;
    if !transaction.no_work_item_is_stored().await? {
        return Ok(0);
    }
    // A database without work items can hold features: those a sync found open.
    let known_features: Vec<Feature> = transaction.features(&made_up_feature_ids).await?;
    transaction
        .save_features(&features_once_saved(&known_features, &made_up_features))
        .await?;
    for made_up_work_item in &made_up_work_items {
        transaction.save_synced_work_item(made_up_work_item).await?;
    }
    transaction.commit().await?;
    Ok(made_up_work_items.len())
}
