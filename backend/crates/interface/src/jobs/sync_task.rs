use factory_application::ports::repositories::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use factory_application::ports::repositories::sync_run_repository::SyncRunStart;
use factory_application::started_sync_run::StartedSyncRun;
use factory_application::use_cases::commands::sync_runs::start_sync_run::StartSyncRunError;
use factory_application::use_cases::processes::ask_for_sync_run::{
    AskedSync, PortsOfAskedSync, ask_for_sync_run,
};
use factory_application::use_cases::processes::perform_sync_run::perform_sync_run;
use factory_domain::aggregates::sync_run::SyncRun;

use crate::http::app_state::AppState;

/// Asks for a run and performs it in the background; returns the run (the running one when the program performs one).
/// The run reads what the configuration in force at its start says, to its end.
pub async fn sync_in_background(app_state: &AppState) -> Result<SyncRunStart, StartSyncRunError> {
    let ports_of_asked_sync: PortsOfAskedSync<'_> = PortsOfAskedSync {
        gitlab_reader: app_state.gitlab_reader.clone(),
        floor_configurations: app_state.floor_configurations.as_ref(),
        sync_runs: app_state.copy_of_gitlab_repositories.sync_runs.as_ref(),
    };
    match ask_for_sync_run(ports_of_asked_sync, &app_state.performed_sync_run).await? {
        AskedSync::AlreadyRunning(sync_run) => Ok(SyncRunStart::AlreadyRunning(sync_run)),
        AskedSync::Started(started_sync_run) => {
            let sync_run: SyncRun = started_sync_run.sync_run.clone();
            tokio::spawn(perform_in_task(*started_sync_run, app_state.clone()));
            Ok(SyncRunStart::Started(sync_run))
        }
    }
}

async fn perform_in_task(started_sync_run: StartedSyncRun, app_state: AppState) {
    let sync_run_id: i64 = started_sync_run.sync_run.id;
    let copy_of_gitlab_repositories: CopyOfGitlabRepositories =
        app_state.copy_of_gitlab_repositories;
    if let Err(repository_error) = perform_sync_run(
        started_sync_run,
        &copy_of_gitlab_repositories,
        app_state.pause.as_ref(),
    )
    .await
    {
        tracing::error!(
            "sync run {sync_run_id}: its end could not be recorded, the next sync asked for marks it as failed: {repository_error}"
        );
    }
}
