use factory_application::use_cases::commands::sync_runs::start_sync_run::StartSyncRunError;

use crate::http::app_state::AppState;
use crate::jobs::sync_task::sync_in_background;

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
