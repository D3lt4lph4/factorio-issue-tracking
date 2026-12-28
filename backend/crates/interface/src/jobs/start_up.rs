use std::sync::Arc;

use factory_application::configuration_in_force::CheckedConfiguration;
use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_application::use_cases::commands::copy_of_gitlab::fill_with_sample_work_items::{
    PortsOfSampleWorkItems, fill_with_sample_work_items,
};
use factory_application::use_cases::commands::sync_runs::start_sync_run::StartSyncRunError;
use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;
use factory_domain::computed::floor_plan::FloorPlan;

use crate::http::app_state::AppState;
use crate::jobs::sync_task::sync_in_background;

/// Built from the configuration the program starts with; one saved afterwards leaves the stored work items alone.
pub async fn show_sample_work_items(
    ports_of_sample_work_items: PortsOfSampleWorkItems<'_>,
    checked_configuration: &CheckedConfiguration,
) -> Result<(), RepositoryError> {
    let Ok(floor_configuration): &Result<Arc<FloorPlan>, Vec<PlacedFault>> =
        &checked_configuration.floor_configuration
    else {
        tracing::warn!("no sample work item is made up: the stored configuration has faults");
        return Ok(());
    };
    let saved_work_item_count: usize =
        fill_with_sample_work_items(ports_of_sample_work_items, floor_configuration).await?;
    if saved_work_item_count > 0 {
        tracing::info!("saved {saved_work_item_count} sample work items");
    }
    Ok(())
}

/// In the background: start-up does not wait for GitLab, and goes on when the sync cannot start.
pub async fn start_first_sync(app_state: &AppState) {
    match sync_in_background(app_state).await {
        Ok(_) => {}
        Err(StartSyncRunError::GitlabNotConfigured) => {
            tracing::info!("GitLab is not configured (GITLAB_URL, GITLAB_TOKEN); sync is off");
        }
        Err(StartSyncRunError::FaultyConfiguration(error)) => {
            tracing::warn!("the first sync is not started: {error}");
        }
        Err(StartSyncRunError::Repository(repository_error)) => {
            tracing::error!("could not start the first sync: {repository_error}");
        }
    }
}
