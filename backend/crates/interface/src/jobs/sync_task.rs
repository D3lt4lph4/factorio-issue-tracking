use factory_application::ports::repositories::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use factory_application::ports::repositories::sync_run_repository::SyncRunStart;
use factory_application::use_cases::commands::sync_runs::start_sync_run::{
    AskedSyncRun, StartSyncRunError, start_sync_run,
};
use factory_application::use_cases::processes::perform_sync_run::perform_sync_run;
use factory_domain::aggregates::sync_run::SyncRun;

use crate::http::app_state::AppState;

/// Records a run and performs it in the background; returns the run (the running one when one already is).
/// The run reads what the configuration in force at its start says, to its end.
pub async fn sync_in_background(app_state: &AppState) -> Result<SyncRunStart, StartSyncRunError> {
    let copy_of_gitlab_repositories: CopyOfGitlabRepositories =
        app_state.copy_of_gitlab_repositories.clone();
    let AskedSyncRun {
        sync_run_start,
        sync_source,
    }: AskedSyncRun = start_sync_run(
        app_state.gitlab_reader.clone(),
        &app_state.configuration_in_force,
        copy_of_gitlab_repositories.sync_runs.as_ref(),
    )
    .await?;
    if let SyncRunStart::Started(sync_run) = &sync_run_start {
        let sync_run: SyncRun = sync_run.clone();
        tokio::spawn(async move {
            if let Err(repository_error) =
                perform_sync_run(&sync_source, &copy_of_gitlab_repositories, &sync_run).await
            {
                tracing::error!(
                    "sync run {}: its end could not be recorded: {repository_error}",
                    sync_run.id
                );
            }
        });
    }
    Ok(sync_run_start)
}
