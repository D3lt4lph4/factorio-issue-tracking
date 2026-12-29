use factory_application::ports::repositories::repository_error::RepositoryError;
use factory_application::ports::repositories::sync_run_repository::SyncRunStart;
use factory_application::use_cases::commands::sync_runs::start_sync_run::StartSyncRunError;
use factory_application::use_cases::processes::ask_for_sync_run::{
    AskedSync, PortsOfAskedSync, SyncRunToPerform, ask_for_sync_run,
};
use factory_domain::aggregates::sync_run::SyncRun;

use crate::http::app_state::AppState;

/// Asks for a run and lets it copy in the background; returns the run (the running one when the program performs one).
/// The run reads what the configuration in force at its start says, to its end.
pub async fn sync_in_background(app_state: &AppState) -> Result<SyncRunStart, StartSyncRunError> {
    let ports_of_asked_sync: PortsOfAskedSync<'_> = PortsOfAskedSync {
        gitlab_reader: app_state.gitlab_reader.clone(),
        floor_configurations: app_state.floor_configurations.as_ref(),
        copy_of_gitlab_repositories: app_state.copy_of_gitlab_repositories.clone(),
        pause: app_state.pause.clone(),
    };
    match ask_for_sync_run(ports_of_asked_sync, &app_state.performed_sync_run).await? {
        AskedSync::AlreadyRunning(sync_run) => Ok(SyncRunStart::AlreadyRunning(sync_run)),
        AskedSync::Started(sync_run_to_perform) => {
            let sync_run: SyncRun = sync_run_to_perform.sync_run.clone();
            tokio::spawn(perform_in_task(sync_run_to_perform));
            Ok(SyncRunStart::Started(sync_run))
        }
    }
}

async fn perform_in_task(sync_run_to_perform: SyncRunToPerform) {
    let SyncRunToPerform { sync_run, copying }: SyncRunToPerform = sync_run_to_perform;
    let ended_sync_run: Result<SyncRun, RepositoryError> = copying.await;
    if let Err(repository_error) = ended_sync_run {
        tracing::error!(
            "sync run {}: its end could not be recorded, the next sync asked for marks it as failed: {repository_error}",
            sync_run.id
        );
    }
}
