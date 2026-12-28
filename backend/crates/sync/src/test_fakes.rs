//! A fake GitLab side and an in-memory store for the orchestration tests.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use chrono::{DateTime, TimeZone, Utc};
use factory_domain::aggregates::feature::FeatureAtSource;
use factory_domain::aggregates::feature::feature_state::FeatureState;
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_domain::aggregates::sync_run::SyncRun;
use factory_domain::aggregates::sync_run::sync_counts::SyncCounts;
use factory_domain::aggregates::sync_run::sync_state::SyncState;
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_domain::label::Label;
use factory_gitlab::{GitlabError, Issue, IssuesToRead};
use factory_postgres::StoreError;
use factory_postgres::sync_run::SyncRunStart;

use crate::issue_source::IssueSource;
use crate::sync_store::SyncStore;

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

pub fn open_feature(source_ref: &str) -> FeatureAtSource {
    FeatureAtSource {
        source_ref: source_ref.to_string(),
        title: format!("Feature {source_ref}"),
        web_url: Some(format!("https://gitlab.example/epics/{source_ref}")),
        state: Some(FeatureState::Opened),
    }
}

pub fn group(path: &str) -> GitlabScopePart {
    GitlabScopePart::Group {
        path: path.to_string(),
    }
}

#[derive(Default)]
pub struct FakeSource {
    pub gitlab_scope_parts: Vec<GitlabScopePart>,
    pub issues: Vec<Issue>,
    /// What the source says is open; `None` for a source that tells no state.
    pub open_features_at_source: Option<Vec<FeatureAtSource>>,
    pub fail_label_changes: bool,
    /// What each run asked for.
    pub issues_to_read_by_run: Mutex<Vec<Vec<IssuesToRead>>>,
}

impl FakeSource {
    /// A source of one issue, for a run whose issues do not matter beyond that there is something to read.
    pub fn with_one_issue() -> Self {
        Self::with_issues(vec![issue(1)])
    }

    /// A source of the one group `example-group`.
    pub fn with_issues(issues: Vec<Issue>) -> Self {
        Self {
            gitlab_scope_parts: vec![group("example-group")],
            issues,
            ..Self::default()
        }
    }
}

impl IssueSource for FakeSource {
    fn gitlab_scope_parts(&self) -> Vec<GitlabScopePart> {
        self.gitlab_scope_parts.clone()
    }

    async fn changed_issues(
        &self,
        issues_to_read: &[IssuesToRead],
    ) -> Result<Vec<Issue>, GitlabError> {
        self.issues_to_read_by_run
            .lock()
            .unwrap()
            .push(issues_to_read.to_vec());
        Ok(self.issues.clone())
    }

    async fn label_changes(&self, work_item: &WorkItem) -> Result<Vec<LabelChange>, GitlabError> {
        if self.fail_label_changes {
            return Err(GitlabError::Forbidden {
                resource_read: "label events".to_string(),
            });
        }
        Ok(vec![LabelChange {
            work_item_id: work_item.id,
            label: Label::from("dev::doing"),
            action: LabelAction::Added,
            changed_at: work_item.created_at,
        }])
    }

    async fn merge_requests(&self, work_item: &WorkItem) -> Result<Vec<MergeRequest>, GitlabError> {
        Ok(vec![MergeRequest {
            id: work_item.id + 1000,
            iid: 1,
            repository: "example-group/api".to_string(),
            work_item_id: Some(work_item.id),
            title: "Merge request".to_string(),
            state: "opened".to_string(),
            web_url: "https://gitlab.example/mr".to_string(),
            reviewers: vec![],
            created_at: work_item.created_at,
            updated_at: work_item.created_at,
            merged_at: None,
        }])
    }

    async fn open_features(&self) -> Result<Option<Vec<FeatureAtSource>>, GitlabError> {
        Ok(self.open_features_at_source.clone())
    }
}

/// Keeps sync runs and saved work items in memory, with the same "one running at a time" rule as the database.
#[derive(Default)]
pub struct FakeStore {
    pub last_read_at_by_scope_part: Mutex<HashMap<GitlabScopePart, DateTime<Utc>>>,
    pub sync_runs: Mutex<Vec<SyncRun>>,
    pub saved_synced_work_items: Mutex<Vec<SyncedWorkItem>>,
    /// One list per time the open features were saved.
    pub saved_open_features_at_source: Mutex<Vec<Vec<FeatureAtSource>>>,
    /// How many work items were already saved each time the open features were.
    pub work_item_counts_before_open_features: Mutex<Vec<usize>>,
}

impl SyncStore for FakeStore {
    async fn start(&self) -> Result<SyncRunStart, StoreError> {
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

    async fn last_read_at(
        &self,
        gitlab_scope_part: &GitlabScopePart,
    ) -> Result<Option<DateTime<Utc>>, StoreError> {
        let last_read_at_by_scope_part: MutexGuard<HashMap<GitlabScopePart, DateTime<Utc>>> =
            self.last_read_at_by_scope_part.lock().unwrap();
        Ok(last_read_at_by_scope_part.get(gitlab_scope_part).copied())
    }

    async fn save_last_read_at(
        &self,
        gitlab_scope_part: &GitlabScopePart,
        last_read_at: DateTime<Utc>,
    ) -> Result<(), StoreError> {
        self.last_read_at_by_scope_part
            .lock()
            .unwrap()
            .insert(gitlab_scope_part.clone(), last_read_at);
        Ok(())
    }

    async fn save(&self, synced_work_item: &SyncedWorkItem) -> Result<(), StoreError> {
        self.saved_synced_work_items
            .lock()
            .unwrap()
            .push(synced_work_item.clone());
        Ok(())
    }

    async fn save_open_features(
        &self,
        open_features_at_source: &[FeatureAtSource],
    ) -> Result<(), StoreError> {
        let saved_work_item_count: usize = self.saved_synced_work_items.lock().unwrap().len();
        self.work_item_counts_before_open_features
            .lock()
            .unwrap()
            .push(saved_work_item_count);
        self.saved_open_features_at_source
            .lock()
            .unwrap()
            .push(open_features_at_source.to_vec());
        Ok(())
    }

    async fn finish_succeeded(
        &self,
        sync_run_id: i64,
        sync_counts: SyncCounts,
    ) -> Result<SyncRun, StoreError> {
        let mut sync_runs: MutexGuard<Vec<SyncRun>> = self.sync_runs.lock().unwrap();
        let sync_run: &mut SyncRun = &mut sync_runs[sync_run_id as usize - 1];
        sync_run.state = SyncState::Succeeded;
        sync_run.finished_at = Some(Utc::now());
        sync_run.counts = Some(sync_counts);
        Ok(sync_run.clone())
    }

    async fn finish_failed(
        &self,
        sync_run_id: i64,
        error_message: &str,
    ) -> Result<SyncRun, StoreError> {
        let mut sync_runs: MutexGuard<Vec<SyncRun>> = self.sync_runs.lock().unwrap();
        let sync_run: &mut SyncRun = &mut sync_runs[sync_run_id as usize - 1];
        sync_run.state = SyncState::Failed;
        sync_run.finished_at = Some(Utc::now());
        sync_run.error_message = Some(error_message.to_string());
        Ok(sync_run.clone())
    }
}
