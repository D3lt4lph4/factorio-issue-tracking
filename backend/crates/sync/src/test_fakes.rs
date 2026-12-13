//! A fake GitLab side and an in-memory store for the orchestration tests.

use std::sync::Mutex;

use chrono::{DateTime, TimeZone, Utc};
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::merge_request::MergeRequest;
use factory_domain::sync_run::{SyncCounts, SyncRun, SyncState};
use factory_domain::synced_work_item::SyncedWorkItem;
use factory_domain::work_item::WorkItem;
use factory_gitlab::{GitlabError, Issue};
use factory_store::StoreError;
use factory_store::sync_run::StartedRun;

use crate::issue_source::IssueSource;
use crate::sync_store::SyncStore;

pub fn issue(id: i64) -> Issue {
    let at = Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).unwrap();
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
            created_at: at,
            updated_at: at,
            closed_at: None,
            labels: vec![],
        },
        features: vec![],
    }
}

#[derive(Default)]
pub struct FakeSource {
    pub issues: Vec<Issue>,
    pub fail_label_changes: bool,
    pub since_asked: Mutex<Vec<Option<DateTime<Utc>>>>,
}

impl FakeSource {
    pub fn with_issues(issues: Vec<Issue>) -> Self {
        Self {
            issues,
            ..Self::default()
        }
    }
}

impl IssueSource for FakeSource {
    async fn changed_issues(
        &self,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<Issue>, GitlabError> {
        self.since_asked.lock().unwrap().push(since);
        Ok(self.issues.clone())
    }

    async fn label_changes(&self, work_item: &WorkItem) -> Result<Vec<LabelChange>, GitlabError> {
        if self.fail_label_changes {
            return Err(GitlabError::Forbidden {
                what: "label events".to_string(),
            });
        }
        Ok(vec![LabelChange {
            work_item_id: work_item.id,
            label: "dev::doing".to_string(),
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
}

/// Keeps sync runs and saved work items in memory, with the same "one running at a time" rule as the database.
#[derive(Default)]
pub struct FakeStore {
    pub runs: Mutex<Vec<SyncRun>>,
    pub saved: Mutex<Vec<SyncedWorkItem>>,
}

impl SyncStore for FakeStore {
    async fn start(&self) -> Result<StartedRun, StoreError> {
        let mut runs = self.runs.lock().unwrap();
        if let Some(running) = runs.iter().find(|run| run.state == SyncState::Running) {
            return Ok(StartedRun::AlreadyRunning(running.clone()));
        }
        let run = SyncRun {
            id: runs.len() as i64 + 1,
            state: SyncState::Running,
            // Each run starts a minute after the previous one.
            started_at: Utc.with_ymd_and_hms(2026, 12, 10, 8, 0, 0).unwrap()
                + chrono::Duration::minutes(runs.len() as i64),
            finished_at: None,
            error_message: None,
            counts: None,
        };
        runs.push(run.clone());
        Ok(StartedRun::Started(run))
    }

    async fn last_succeeded_started_at(&self) -> Result<Option<DateTime<Utc>>, StoreError> {
        Ok(self
            .runs
            .lock()
            .unwrap()
            .iter()
            .filter(|run| run.state == SyncState::Succeeded)
            .map(|run| run.started_at)
            .max())
    }

    async fn save(&self, synced: &SyncedWorkItem) -> Result<(), StoreError> {
        self.saved.lock().unwrap().push(synced.clone());
        Ok(())
    }

    async fn finish_succeeded(
        &self,
        run_id: i64,
        counts: SyncCounts,
    ) -> Result<SyncRun, StoreError> {
        let mut runs = self.runs.lock().unwrap();
        let run = &mut runs[run_id as usize - 1];
        run.state = SyncState::Succeeded;
        run.finished_at = Some(Utc::now());
        run.counts = Some(counts);
        Ok(run.clone())
    }

    async fn finish_failed(&self, run_id: i64, message: &str) -> Result<SyncRun, StoreError> {
        let mut runs = self.runs.lock().unwrap();
        let run = &mut runs[run_id as usize - 1];
        run.state = SyncState::Failed;
        run.finished_at = Some(Utc::now());
        run.error_message = Some(message.to_string());
        Ok(run.clone())
    }
}
