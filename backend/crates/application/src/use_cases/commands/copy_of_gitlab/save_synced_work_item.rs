use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use factory_domain::computed::copying_from_gitlab::features_once_saved::features_once_saved;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::ReadingOfWorkItem;
use factory_domain::computed::copying_from_gitlab::synced_work_item_once_saved::synced_work_item_once_saved;

use crate::ports::repositories::copy_of_gitlab_transaction::CopyOfGitlabTransaction;
use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::synced_work_item_repository::SyncedWorkItemRepository;

/// Saves what a sync run read about one work item, the features it names included.
pub async fn save_synced_work_item(
    synced_work_items: &dyn SyncedWorkItemRepository,
    reading_of_work_item: &ReadingOfWorkItem,
) -> Result<(), RepositoryError> {
    let read_features: &[Feature] = &reading_of_work_item.features;
    let read_feature_ids: Vec<&str> = read_features
        .iter()
        .map(|read_feature: &Feature| read_feature.id.as_str())
        .collect();
    let mut transaction: Box<dyn CopyOfGitlabTransaction + '_> =
        synced_work_items.begin_transaction().await?;
    let known_synced_work_item: Option<SyncedWorkItem> = transaction
        .synced_work_item(reading_of_work_item.work_item.id)
        .await?;
    let known_features: Vec<Feature> = transaction.features(&read_feature_ids).await?;
    transaction
        .save_features(&features_once_saved(&known_features, read_features))
        .await?;
    transaction
        .save_synced_work_item(&synced_work_item_once_saved(
            known_synced_work_item,
            reading_of_work_item,
        ))
        .await?;
    transaction.commit().await
}
