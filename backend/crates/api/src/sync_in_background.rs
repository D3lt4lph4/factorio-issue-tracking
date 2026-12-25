use factory_store::StoreError;
use factory_store::sync_run::SyncRunStart;
use factory_sync::run_sync;

use crate::app_state::AppState;

/// Why no sync could be started.
#[derive(Debug, thiserror::Error)]
pub enum SyncStartError {
    #[error(
        "GitLab is not configured: set GITLAB_URL and GITLAB_TOKEN in .env and restart the back end"
    )]
    GitlabNotConfigured,
    #[error("{0}")]
    Store(#[from] StoreError),
}

/// Records a run and performs it in the background; returns the run (the running one when one already is).
pub async fn sync_in_background(app_state: &AppState) -> Result<SyncRunStart, SyncStartError> {
    let Some(gitlab_issue_source) = app_state.gitlab_issue_source.clone() else {
        return Err(SyncStartError::GitlabNotConfigured);
    };
    let sync_run_start = factory_store::sync_run::start(&app_state.database).await?;
    if let SyncRunStart::Started(sync_run) = &sync_run_start {
        let database = app_state.database.clone();
        let sync_run_id = sync_run.id;
        tokio::spawn(async move {
            if let Err(store_error) =
                run_sync(gitlab_issue_source.as_ref(), &database, sync_run_id).await
            {
                tracing::error!(
                    "sync run {sync_run_id}: its end could not be recorded: {store_error}"
                );
            }
        });
    }
    Ok(sync_run_start)
}
