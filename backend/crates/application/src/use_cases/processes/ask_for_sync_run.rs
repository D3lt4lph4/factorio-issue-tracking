mod perform_sync_run;
mod started_sync_run;
#[cfg(test)]
mod test_fakes;

use std::sync::Arc;

use factory_domain::aggregates::sync_run::SyncRun;
use futures::future::{BoxFuture, FutureExt};

use crate::performed_sync_run::{LockedPerformedSyncRun, PerformedSyncRun, SyncRunPerformance};
use crate::ports::gitlab::gitlab_reader::GitlabReader;
use crate::ports::machine::pause::Pause;
use crate::ports::repositories::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use crate::ports::repositories::floor_configuration_repository::FloorConfigurationRepository;
use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::sync_run_repository::{SyncRunRepository, SyncRunStart};
use crate::use_cases::commands::sync_runs::fail_interrupted_sync_runs::fail_interrupted_sync_runs;
use crate::use_cases::commands::sync_runs::start_sync_run::{
    AskedSyncRun, StartSyncRunError, start_sync_run,
};
use crate::use_cases::processes::ask_for_sync_run::perform_sync_run::perform_sync_run;
use crate::use_cases::processes::ask_for_sync_run::started_sync_run::StartedSyncRun;

/// What asking for a sync, then performing it, reads and changes. There is no `gitlab_reader` when the address or the token of GitLab is not set.
pub struct PortsOfAskedSync<'a> {
    pub gitlab_reader: Option<Arc<dyn GitlabReader>>,
    pub floor_configurations: &'a dyn FloorConfigurationRepository,
    pub copy_of_gitlab_repositories: CopyOfGitlabRepositories,
    pub pause: Arc<dyn Pause>,
}

/// What became of a sync that was asked for.
pub enum AskedSync {
    Started(SyncRunToPerform),
    /// The program is performing this one already, and only one runs at a time.
    AlreadyRunning(SyncRun),
}

/// A run that has started, and the copying from GitLab that it is made of.
pub struct SyncRunToPerform {
    pub sync_run: SyncRun,
    /// Runs when the caller awaits it, here or in a task, and gives the run once ended. Dropped before its end, it leaves
    /// the run interrupted. An error means that the end could not be recorded.
    pub copying: BoxFuture<'static, Result<SyncRun, RepositoryError>>,
}

/// Starts a sync run, unless the program is performing one. A run noted as running that it is not performing is
/// interrupted: its end could not be recorded. It is marked as failed first, then the new one starts. Stopped between the
/// two, no run is running, and the next sync asked for starts one. Nothing is read from GitLab before the caller runs the
/// `copying` of the run, so that it can answer first.
pub async fn ask_for_sync_run(
    ports_of_asked_sync: PortsOfAskedSync<'_>,
    performed_sync_run: &PerformedSyncRun,
) -> Result<AskedSync, StartSyncRunError> {
    let PortsOfAskedSync {
        gitlab_reader,
        floor_configurations,
        copy_of_gitlab_repositories,
        pause,
    }: PortsOfAskedSync<'_> = ports_of_asked_sync;
    let sync_runs: &dyn SyncRunRepository = copy_of_gitlab_repositories.sync_runs.as_ref();
    // Held to the end: another caller must not start a run between the look and the marking, which would fail that one.
    let mut locked_performed_sync_run: LockedPerformedSyncRun<'_> = performed_sync_run.lock().await;
    let mut asked_sync_run: AskedSyncRun =
        start_sync_run(gitlab_reader.clone(), floor_configurations, sync_runs).await?;
    if let SyncRunStart::AlreadyRunning(sync_run) = &asked_sync_run.sync_run_start
        && !locked_performed_sync_run.is(sync_run.id)
    {
        tracing::warn!(
            "sync run {} is noted as running, and nothing performs it: marking it as failed before starting another",
            sync_run.id
        );
        fail_interrupted_sync_runs(sync_runs).await?;
        asked_sync_run = start_sync_run(gitlab_reader, floor_configurations, sync_runs).await?;
    }
    let AskedSyncRun {
        sync_run_start,
        sync_source,
    }: AskedSyncRun = asked_sync_run;
    Ok(match sync_run_start {
        SyncRunStart::Started(sync_run) => {
            let sync_run_performance: Arc<SyncRunPerformance> =
                locked_performed_sync_run.begin(sync_run.id);
            let started_sync_run: StartedSyncRun = StartedSyncRun {
                sync_run: sync_run.clone(),
                sync_source,
            };
            AskedSync::Started(SyncRunToPerform {
                sync_run,
                copying: async move {
                    // Held until the end is recorded, or the copying is dropped: the program performs the run until then.
                    let _sync_run_performance: Arc<SyncRunPerformance> = sync_run_performance;
                    perform_sync_run(
                        started_sync_run,
                        &copy_of_gitlab_repositories,
                        pause.as_ref(),
                    )
                    .await
                }
                .boxed(),
            })
        }
        SyncRunStart::AlreadyRunning(sync_run) => AskedSync::AlreadyRunning(sync_run),
    })
}

#[cfg(test)]
mod tests {
    use std::sync::MutexGuard;

    use factory_domain::aggregates::sync_run::sync_state::SyncState;

    use crate::use_cases::processes::ask_for_sync_run::test_fakes::{
        FakeGitlab, FakeStore, asked_sync, sync_of_example_group, sync_run_to_perform,
    };

    use super::*;

    const EVERY_TRY: usize = usize::MAX;

    fn one_issue_gitlab() -> Arc<FakeGitlab> {
        Arc::new(FakeGitlab::with_one_issue())
    }

    fn store_with_configuration() -> Arc<FakeStore> {
        let fake_store: Arc<FakeStore> = Arc::default();
        fake_store.save_configuration_reading_groups(&["example-group"]);
        fake_store
    }

    /// The state of each run, in the order in which they started.
    fn states_of_sync_runs(fake_store: &FakeStore) -> Vec<SyncState> {
        let sync_runs: MutexGuard<Vec<SyncRun>> = fake_store.sync_runs.lock().unwrap();
        sync_runs
            .iter()
            .map(|sync_run: &SyncRun| sync_run.state)
            .collect()
    }

    #[tokio::test]
    async fn a_run_whose_end_could_not_be_recorded_is_failed_and_the_next_one_runs() {
        let fake_store: Arc<FakeStore> = store_with_configuration();
        *fake_store.refused_end_count.lock().unwrap() = EVERY_TRY;
        let sync_run_to_perform: SyncRunToPerform =
            sync_run_to_perform(&one_issue_gitlab(), &fake_store).await;
        assert!(sync_run_to_perform.copying.await.is_err());
        assert_eq!(states_of_sync_runs(&fake_store), [SyncState::Running]);
        *fake_store.refused_end_count.lock().unwrap() = 0;
        sync_of_example_group(&one_issue_gitlab(), &fake_store).await;
        assert_eq!(
            states_of_sync_runs(&fake_store),
            [SyncState::Failed, SyncState::Succeeded]
        );
    }

    #[tokio::test]
    async fn a_run_that_the_program_performs_is_not_failed_when_a_sync_is_asked_for() {
        let fake_store: Arc<FakeStore> = store_with_configuration();
        let sync_run_to_perform: SyncRunToPerform =
            sync_run_to_perform(&one_issue_gitlab(), &fake_store).await;
        let AskedSync::AlreadyRunning(reported_sync_run): AskedSync =
            asked_sync(&one_issue_gitlab(), &fake_store).await
        else {
            panic!("a second run started beside the first");
        };
        assert_eq!(reported_sync_run, sync_run_to_perform.sync_run);
        assert_eq!(states_of_sync_runs(&fake_store), [SyncState::Running]);
    }

    #[tokio::test]
    async fn a_run_whose_task_panicked_is_failed_when_a_sync_is_asked_for() {
        let fake_store: Arc<FakeStore> = store_with_configuration();
        let abandoned_sync_run: SyncRunToPerform =
            sync_run_to_perform(&one_issue_gitlab(), &fake_store).await;
        let panicked_task: Result<(), tokio::task::JoinError> = tokio::spawn(async move {
            let _abandoned_sync_run: SyncRunToPerform = abandoned_sync_run;
            panic!("a fault of the program");
        })
        .await;
        assert!(panicked_task.is_err());
        let _sync_run_to_perform: SyncRunToPerform =
            sync_run_to_perform(&one_issue_gitlab(), &fake_store).await;
        assert_eq!(
            states_of_sync_runs(&fake_store),
            [SyncState::Failed, SyncState::Running]
        );
    }

    #[tokio::test]
    async fn of_two_callers_that_find_an_interrupted_run_one_starts_a_run_and_the_other_sees_it_running()
     {
        let fake_store: Arc<FakeStore> = store_with_configuration();
        drop(sync_run_to_perform(&one_issue_gitlab(), &fake_store).await);
        let fake_gitlab: Arc<FakeGitlab> = one_issue_gitlab();
        match tokio::join!(
            asked_sync(&fake_gitlab, &fake_store),
            asked_sync(&fake_gitlab, &fake_store)
        ) {
            (AskedSync::Started(started), AskedSync::AlreadyRunning(seen_running))
            | (AskedSync::AlreadyRunning(seen_running), AskedSync::Started(started)) => {
                assert_eq!(seen_running, started.sync_run);
            }
            _ => panic!("one caller starts a run and the other sees it running"),
        }
        assert_eq!(
            states_of_sync_runs(&fake_store),
            [SyncState::Failed, SyncState::Running]
        );
    }
}
