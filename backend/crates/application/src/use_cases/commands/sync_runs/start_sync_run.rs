use std::sync::Arc;

use crate::configuration_in_force::{
    ConfigurationInForce, ConfigurationInForceError, configuration_in_force,
};
use crate::ports::gitlab::gitlab_reader::GitlabReader;
use crate::ports::repositories::floor_configuration_repository::FloorConfigurationRepository;
use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::sync_run_repository::{SyncRunRepository, SyncRunStart};
use crate::sync_source::SyncSource;

/// Whether a run started, and what it copies from when it did.
pub struct AskedSyncRun {
    pub sync_run_start: SyncRunStart,
    pub sync_source: SyncSource,
}

/// Why no sync run could be started.
#[derive(Debug, thiserror::Error)]
pub enum StartSyncRunError {
    #[error(
        "GitLab is not configured: set GITLAB_URL and GITLAB_TOKEN in .env and restart the back end"
    )]
    GitlabNotConfigured,
    #[error("{0}")]
    ConfigurationInForce(#[from] ConfigurationInForceError),
    #[error("{0}")]
    Repository(#[from] RepositoryError),
}

/// Records a sync run as running, unless one already is; performing it is left to the caller. There is no
/// `gitlab_reader` when the address or the token of GitLab is not set.
pub async fn start_sync_run(
    gitlab_reader: Option<Arc<dyn GitlabReader>>,
    floor_configurations: &dyn FloorConfigurationRepository,
    sync_runs: &dyn SyncRunRepository,
) -> Result<AskedSyncRun, StartSyncRunError> {
    let gitlab_reader: Arc<dyn GitlabReader> =
        gitlab_reader.ok_or(StartSyncRunError::GitlabNotConfigured)?;
    let ConfigurationInForce { floor_plan, .. }: ConfigurationInForce =
        configuration_in_force(floor_configurations).await?;
    let sync_run_start: SyncRunStart = sync_runs.start().await?;
    Ok(AskedSyncRun {
        sync_run_start,
        sync_source: SyncSource {
            gitlab_reader,
            floor_plan,
        },
    })
}
