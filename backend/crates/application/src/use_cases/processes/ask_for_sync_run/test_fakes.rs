//! A fake GitLab and the repositories kept in memory, for the tests of a sync run.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use chrono::{DateTime, TimeZone, Utc};
use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::feature::feature_state::FeatureState;
use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_domain::aggregates::last_reading_of_gitlab::LastReadingOfGitlab;
use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use factory_domain::aggregates::sync_run::sync_state::SyncState;
use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::what_to_read_from_gitlab::IssuesToRead;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use factory_domain::label::Label;
use futures::future::{BoxFuture, FutureExt};

use crate::performed_sync_run::PerformedSyncRun;
use crate::ports::gitlab::gitlab_read_error::GitlabReadError;
use crate::ports::gitlab::gitlab_reader::{GitlabReader, Issue};
use crate::ports::machine::pause::Pause;
use crate::ports::repositories::copy_of_gitlab_repositories::CopyOfGitlabRepositories;
use crate::ports::repositories::copy_of_gitlab_transaction::CopyOfGitlabTransaction;
use crate::ports::repositories::feature_repository::FeatureRepository;
use crate::ports::repositories::floor_configuration_repository::{
    FloorConfigurationRepository, SavedFloorConfiguration,
};
use crate::ports::repositories::last_reading_of_gitlab_repository::LastReadingOfGitlabRepository;
use crate::ports::repositories::repository_error::RepositoryError;
use crate::ports::repositories::sync_run_repository::{SyncRunRepository, SyncRunStart};
use crate::ports::repositories::synced_work_item_repository::SyncedWorkItemRepository;
use crate::test_saved_configuration::{configuration_saved_with, document_reading_groups};
use crate::use_cases::processes::ask_for_sync_run::{
    AskedSync, PortsOfAskedSync, SyncRunToPerform, ask_for_sync_run,
};

pub fn issue(id: i64) -> Issue {
    let created_at: DateTime<Utc> = Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).unwrap();
    Issue {
        work_item: WorkItem {
            id,
            iid: id,
            project_path: "example-group/connectors".to_string(),
            title: format!("Issue {id}"),
            description: None,
            state: "opened".to_string(),
            web_url: format!("https://gitlab.example/issues/{id}"),
            assignees: vec![],
            iteration: None,
            start_date: None,
            due_date: None,
            created_at,
            updated_at: created_at,
            closed_at: None,
            labels: vec![],
            created_by_email: false,
        },
        features: vec![],
    }
}

/// The one merge request this GitLab relates to the issue of a work item.
pub fn merge_request_of(work_item: &WorkItem) -> MergeRequest {
    MergeRequest {
        id: work_item.id + 1000,
        iid: work_item.id,
        repository: "example-group/api".to_string(),
        title: "Merge request".to_string(),
        state: "opened".to_string(),
        web_url: "https://gitlab.example/mr".to_string(),
        reviewers: vec![],
        created_at: work_item.created_at,
        updated_at: work_item.created_at,
        merged_at: None,
    }
}

pub fn open_feature(feature_id: &str) -> Feature {
    Feature {
        id: feature_id.to_string(),
        title: format!("Feature {feature_id}"),
        web_url: Some(format!("https://gitlab.example/epics/{feature_id}")),
        state: Some(FeatureState::Opened),
    }
}

/// Runs a sync whose configuration names the one group `example-group`.
pub async fn sync_of_example_group(
    fake_gitlab: &Arc<FakeGitlab>,
    fake_store: &Arc<FakeStore>,
) -> SyncRun {
    sync_of_groups(fake_gitlab, fake_store, &["example-group"]).await
}

/// Saves a configuration that names these groups, asks for a sync, and performs it when it starts; returns the run already
/// running when there is one.
pub async fn sync_of_groups(
    fake_gitlab: &Arc<FakeGitlab>,
    fake_store: &Arc<FakeStore>,
    group_paths: &[&str],
) -> SyncRun {
    fake_store.save_configuration_reading_groups(group_paths);
    match asked_sync(fake_gitlab, fake_store).await {
        AskedSync::Started(sync_run_to_perform) => sync_run_to_perform.copying.await.unwrap(),
        AskedSync::AlreadyRunning(sync_run) => sync_run,
    }
}

/// Asks for a sync with the configuration in force, and does not perform it.
pub async fn asked_sync(fake_gitlab: &Arc<FakeGitlab>, fake_store: &Arc<FakeStore>) -> AskedSync {
    let gitlab_reader: Arc<dyn GitlabReader> = fake_gitlab.clone();
    let ports_of_asked_sync: PortsOfAskedSync<'_> = PortsOfAskedSync {
        gitlab_reader: Some(gitlab_reader),
        floor_configurations: fake_store.as_ref(),
        copy_of_gitlab_repositories: copy_of_gitlab_repositories(fake_store),
        // It does not wait between two tries to record an end.
        pause: fake_store.clone(),
    };
    ask_for_sync_run(ports_of_asked_sync, &fake_store.performed_sync_run)
        .await
        .unwrap()
}

/// A run that starts because the program performs none.
pub async fn sync_run_to_perform(
    fake_gitlab: &Arc<FakeGitlab>,
    fake_store: &Arc<FakeStore>,
) -> SyncRunToPerform {
    match asked_sync(fake_gitlab, fake_store).await {
        AskedSync::Started(sync_run_to_perform) => sync_run_to_perform,
        AskedSync::AlreadyRunning(sync_run) => panic!("run {} is performed", sync_run.id),
    }
}

fn copy_of_gitlab_repositories(fake_store: &Arc<FakeStore>) -> CopyOfGitlabRepositories {
    CopyOfGitlabRepositories {
        synced_work_items: fake_store.clone(),
        features: fake_store.clone(),
        last_readings_of_gitlab: fake_store.clone(),
        sync_runs: fake_store.clone(),
    }
}

#[derive(Default)]
pub struct FakeGitlab {
    pub issues: Vec<Issue>,
    /// What GitLab says is open; `None` for a source of features that tells no state.
    pub open_features: Option<Vec<Feature>>,
    pub fail_label_changes: bool,
    /// What each run asked for.
    pub issues_to_read_by_run: Mutex<Vec<Vec<IssuesToRead>>>,
}

impl FakeGitlab {
    /// A GitLab of one issue, for a run whose issues do not matter beyond that there is something to read.
    pub fn with_one_issue() -> Self {
        Self::with_issues(vec![issue(1)])
    }

    pub fn with_issues(issues: Vec<Issue>) -> Self {
        Self {
            issues,
            ..Self::default()
        }
    }
}

impl GitlabReader for FakeGitlab {
    fn changed_issues<'a>(
        &'a self,
        issues_to_read: &'a [IssuesToRead],
        _feature_source: &'a FeatureSourcePlan,
    ) -> BoxFuture<'a, Result<Vec<Issue>, GitlabReadError>> {
        async {
            self.issues_to_read_by_run
                .lock()
                .unwrap()
                .push(issues_to_read.to_vec());
            Ok(self.issues.clone())
        }
        .boxed()
    }

    fn label_changes<'a>(
        &'a self,
        work_item: &'a WorkItem,
    ) -> BoxFuture<'a, Result<Vec<LabelChange>, GitlabReadError>> {
        async {
            if self.fail_label_changes {
                return Err(GitlabReadError::new(
                    "GitLab forbids reading label events: check the token has the `read_api` scope",
                ));
            }
            Ok(vec![LabelChange {
                label: Label::from("dev::doing"),
                action: LabelAction::Added,
                changed_at: work_item.created_at,
            }])
        }
        .boxed()
    }

    fn merge_requests<'a>(
        &'a self,
        work_item: &'a WorkItem,
    ) -> BoxFuture<'a, Result<Vec<MergeRequest>, GitlabReadError>> {
        async { Ok(vec![merge_request_of(work_item)]) }.boxed()
    }

    fn open_features<'a>(
        &'a self,
        _gitlab_scope: &'a GitlabScope,
        _feature_source: &'a FeatureSourcePlan,
    ) -> BoxFuture<'a, Result<Option<Vec<Feature>>, GitlabReadError>> {
        async { Ok(self.open_features.clone()) }.boxed()
    }
}

/// Keeps sync runs and saved work items in memory, with the same "one running at a time" rule as the database.
#[derive(Default)]
pub struct FakeStore {
    /// What the program of the test performs; beside its database, so that each test has its own.
    pub performed_sync_run: PerformedSyncRun,
    /// How many times more the end of a run cannot be recorded.
    pub refused_end_count: Mutex<usize>,
    /// Those asked for, none of them waited.
    pub pauses: Mutex<Vec<Duration>>,
    pub newest_floor_configuration: Mutex<Option<SavedFloorConfiguration>>,
    pub last_read_at_by_scope_part: Mutex<HashMap<GitlabScopePart, DateTime<Utc>>>,
    pub sync_runs: Mutex<Vec<SyncRun>>,
    pub saved_synced_work_items: Mutex<Vec<SyncedWorkItem>>,
    /// One list per time the open features were saved.
    pub saved_open_features: Mutex<Vec<Vec<Feature>>>,
    /// How many work items were already saved each time the open features were.
    pub work_item_counts_before_open_features: Mutex<Vec<usize>>,
}

impl FakeStore {
    pub fn save_configuration_reading_groups(&self, group_paths: &[&str]) {
        let saved_floor_configuration: SavedFloorConfiguration =
            configuration_saved_with(&document_reading_groups(group_paths));
        *self.newest_floor_configuration.lock().unwrap() = Some(saved_floor_configuration);
    }

    /// Changes the run as its end asks, or fails when the store refuses it.
    fn end(
        &self,
        sync_run_id: i64,
        change_to_ended: impl FnOnce(&mut SyncRun),
    ) -> Result<SyncRun, RepositoryError> {
        let mut refused_end_count: MutexGuard<usize> = self.refused_end_count.lock().unwrap();
        if *refused_end_count > 0 {
            *refused_end_count -= 1;
            return Err(RepositoryError::new("the database is gone"));
        }
        let mut sync_runs: MutexGuard<Vec<SyncRun>> = self.sync_runs.lock().unwrap();
        let sync_run: &mut SyncRun = &mut sync_runs[sync_run_id as usize - 1];
        if sync_run.state == SyncState::Running {
            sync_run.finished_at = Some(Utc::now());
            change_to_ended(sync_run);
        }
        Ok(sync_run.clone())
    }
}

impl Pause for FakeStore {
    fn wait(&self, duration: Duration) -> BoxFuture<'_, ()> {
        async move { self.pauses.lock().unwrap().push(duration) }.boxed()
    }
}

impl FloorConfigurationRepository for FakeStore {
    fn newest(&self) -> BoxFuture<'_, Result<Option<SavedFloorConfiguration>, RepositoryError>> {
        async { Ok(self.newest_floor_configuration.lock().unwrap().clone()) }.boxed()
    }

    fn save<'a>(
        &'a self,
        _floor_configuration: &'a FloorConfiguration,
    ) -> BoxFuture<'a, Result<SavedFloorConfiguration, RepositoryError>> {
        unimplemented!("a sync run never asks for it")
    }
}

impl SyncRunRepository for FakeStore {
    fn start(&self) -> BoxFuture<'_, Result<SyncRunStart, RepositoryError>> {
        async {
            let mut sync_runs: MutexGuard<Vec<SyncRun>> = self.sync_runs.lock().unwrap();
            if let Some(running_sync_run) = sync_runs
                .iter()
                .find(|sync_run: &&SyncRun| sync_run.state == SyncState::Running)
            {
                return Ok(SyncRunStart::AlreadyRunning(running_sync_run.clone()));
            }
            let sync_run: SyncRun = SyncRun {
                id: sync_runs.len() as i64 + 1,
                state: SyncState::Running,
                // Each run starts a minute after the previous one.
                started_at: Utc.with_ymd_and_hms(2026, 12, 10, 8, 0, 0).unwrap()
                    + chrono::Duration::minutes(sync_runs.len() as i64),
                finished_at: None,
                error_message: None,
                counts: None,
            };
            sync_runs.push(sync_run.clone());
            Ok(SyncRunStart::Started(sync_run))
        }
        .boxed()
    }

    fn finish_succeeded(
        &self,
        sync_run_id: i64,
        sync_counts: SyncCounts,
    ) -> BoxFuture<'_, Result<SyncRun, RepositoryError>> {
        async move {
            self.end(sync_run_id, |sync_run: &mut SyncRun| {
                sync_run.state = SyncState::Succeeded;
                sync_run.counts = Some(sync_counts);
            })
        }
        .boxed()
    }

    fn finish_failed<'a>(
        &'a self,
        sync_run_id: i64,
        error_message: &'a str,
    ) -> BoxFuture<'a, Result<SyncRun, RepositoryError>> {
        async move {
            self.end(sync_run_id, |sync_run: &mut SyncRun| {
                sync_run.state = SyncState::Failed;
                sync_run.error_message = Some(error_message.to_string());
            })
        }
        .boxed()
    }

    fn fail_interrupted(&self) -> BoxFuture<'_, Result<(), RepositoryError>> {
        async {
            // As a database does, it lets others go on meanwhile.
            tokio::task::yield_now().await;
            for sync_run in self.sync_runs.lock().unwrap().iter_mut() {
                if sync_run.state == SyncState::Running {
                    sync_run.state = SyncState::Failed;
                    sync_run.finished_at = Some(Utc::now());
                }
            }
            Ok(())
        }
        .boxed()
    }

    fn with_id(
        &self,
        _sync_run_id: i64,
    ) -> BoxFuture<'_, Result<Option<SyncRun>, RepositoryError>> {
        unimplemented!("a sync run never asks for it")
    }

    fn all(&self) -> BoxFuture<'_, Result<Vec<SyncRun>, RepositoryError>> {
        unimplemented!("a sync run never asks for it")
    }

    fn latest(&self) -> BoxFuture<'_, Result<Option<SyncRun>, RepositoryError>> {
        unimplemented!("a sync run never asks for it")
    }

    fn last_succeeded(&self) -> BoxFuture<'_, Result<Option<SyncRun>, RepositoryError>> {
        unimplemented!("a sync run never asks for it")
    }
}

impl LastReadingOfGitlabRepository for FakeStore {
    fn last_reading_of<'a>(
        &'a self,
        gitlab_scope_part: &'a GitlabScopePart,
    ) -> BoxFuture<'a, Result<Option<LastReadingOfGitlab>, RepositoryError>> {
        async {
            let last_read_at_by_scope_part: MutexGuard<HashMap<GitlabScopePart, DateTime<Utc>>> =
                self.last_read_at_by_scope_part.lock().unwrap();
            Ok(last_read_at_by_scope_part.get(gitlab_scope_part).map(
                |last_read_at: &DateTime<Utc>| LastReadingOfGitlab {
                    gitlab_scope_part: gitlab_scope_part.clone(),
                    last_read_at: *last_read_at,
                },
            ))
        }
        .boxed()
    }

    fn save<'a>(
        &'a self,
        last_reading_of_gitlab: &'a LastReadingOfGitlab,
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        async {
            self.last_read_at_by_scope_part.lock().unwrap().insert(
                last_reading_of_gitlab.gitlab_scope_part.clone(),
                last_reading_of_gitlab.last_read_at,
            );
            Ok(())
        }
        .boxed()
    }
}

impl SyncedWorkItemRepository for FakeStore {
    fn all(&self) -> BoxFuture<'_, Result<Vec<SyncedWorkItem>, RepositoryError>> {
        unimplemented!("a sync run never asks for it")
    }

    fn begin_transaction(
        &self,
    ) -> BoxFuture<'_, Result<Box<dyn CopyOfGitlabTransaction + '_>, RepositoryError>> {
        async {
            let fake_transaction: Box<dyn CopyOfGitlabTransaction + '_> =
                Box::new(FakeTransaction {
                    fake_store: self,
                    uncommitted_synced_work_items: vec![],
                });
            Ok(fake_transaction)
        }
        .boxed()
    }
}

/// Every work item is new to it, and it forgets the features it saves: no test here looks at them.
struct FakeTransaction<'a> {
    fake_store: &'a FakeStore,
    uncommitted_synced_work_items: Vec<SyncedWorkItem>,
}

impl CopyOfGitlabTransaction for FakeTransaction<'_> {
    fn no_work_item_is_stored(&mut self) -> BoxFuture<'_, Result<bool, RepositoryError>> {
        unimplemented!("a sync run never asks for it")
    }

    fn synced_work_item(
        &mut self,
        _work_item_id: i64,
    ) -> BoxFuture<'_, Result<Option<SyncedWorkItem>, RepositoryError>> {
        async { Ok(None) }.boxed()
    }

    fn features<'a>(
        &'a mut self,
        _feature_ids: &'a [&'a str],
    ) -> BoxFuture<'a, Result<Vec<Feature>, RepositoryError>> {
        async { Ok(vec![]) }.boxed()
    }

    fn save_synced_work_item<'a>(
        &'a mut self,
        synced_work_item: &'a SyncedWorkItem,
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        async {
            self.uncommitted_synced_work_items
                .push(synced_work_item.clone());
            Ok(())
        }
        .boxed()
    }

    fn save_features<'a>(
        &'a mut self,
        _features: &'a [Feature],
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        async { Ok(()) }.boxed()
    }

    fn commit<'a>(self: Box<Self>) -> BoxFuture<'a, Result<(), RepositoryError>>
    where
        Self: 'a,
    {
        async move {
            self.fake_store
                .saved_synced_work_items
                .lock()
                .unwrap()
                .extend(self.uncommitted_synced_work_items);
            Ok(())
        }
        .boxed()
    }
}

impl FeatureRepository for FakeStore {
    fn all(&self) -> BoxFuture<'_, Result<Vec<Feature>, RepositoryError>> {
        unimplemented!("a sync run never asks for it")
    }

    fn save_open<'a>(
        &'a self,
        open_features: &'a [Feature],
    ) -> BoxFuture<'a, Result<(), RepositoryError>> {
        async {
            let saved_work_item_count: usize = self.saved_synced_work_items.lock().unwrap().len();
            self.work_item_counts_before_open_features
                .lock()
                .unwrap()
                .push(saved_work_item_count);
            self.saved_open_features
                .lock()
                .unwrap()
                .push(open_features.to_vec());
            Ok(())
        }
        .boxed()
    }
}
