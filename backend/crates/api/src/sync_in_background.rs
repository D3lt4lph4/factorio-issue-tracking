use std::sync::Arc;

use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_gitlab::GitlabClient;
use factory_postgres::sync_run::SyncRunStart;
use factory_postgres::{PgPool, StoreError};
use factory_sync::{GitlabIssueSource, run_sync};

use crate::app_state::AppState;
use crate::configuration_in_force::FaultyConfiguration;

/// Why no sync could be started.
#[derive(Debug, thiserror::Error)]
pub enum SyncStartError {
    #[error(
        "GitLab is not configured: set GITLAB_URL and GITLAB_TOKEN in .env and restart the back end"
    )]
    GitlabNotConfigured,
    #[error("{0}")]
    FaultyConfiguration(#[from] FaultyConfiguration),
    #[error("{0}")]
    Store(#[from] StoreError),
}

/// Records a run and performs it in the background; returns the run (the running one when one already is).
/// The run reads what the configuration in force at its start says, to its end.
pub async fn sync_in_background(app_state: &AppState) -> Result<SyncRunStart, SyncStartError> {
    let Some(gitlab_client): Option<GitlabClient> = app_state.gitlab_client.clone() else {
        return Err(SyncStartError::GitlabNotConfigured);
    };
    let floor_configuration: Arc<FloorConfiguration> = app_state
        .configuration_in_force
        .current_floor_configuration()?;
    let gitlab_issue_source: GitlabIssueSource = GitlabIssueSource {
        gitlab_client,
        gitlab_scope: floor_configuration.gitlab.clone(),
        feature_source: floor_configuration.feature_source.clone(),
    };
    let sync_run_start: SyncRunStart =
        factory_postgres::sync_run::start(&app_state.database).await?;
    if let SyncRunStart::Started(sync_run) = &sync_run_start {
        let database: PgPool = app_state.database.clone();
        let sync_run: SyncRun = sync_run.clone();
        tokio::spawn(async move {
            if let Err(store_error) = run_sync(&gitlab_issue_source, &database, &sync_run).await {
                tracing::error!(
                    "sync run {}: its end could not be recorded: {store_error}",
                    sync_run.id
                );
            }
        });
    }
    Ok(sync_run_start)
}
