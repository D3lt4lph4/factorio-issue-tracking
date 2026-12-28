use crate::aggregates::synced_work_item::iteration::Iteration;
use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::label::Label;
use chrono::{DateTime, NaiveDate, Utc};

use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;
use crate::test_fixtures::{december, made_up_id};

/// An open work item without label, created on Monday 7 December 2026 at midnight, with a due date far ahead.
pub fn work_item(id: i64) -> WorkItem {
    WorkItem {
        id,
        iid: id,
        project_path: "group/project".to_string(),
        title: format!("Item {id}"),
        description: None,
        state: "opened".to_string(),
        web_url: format!("https://gitlab.example/group/project/-/issues/{id}"),
        assignees: vec![],
        iteration: None,
        start_date: None,
        due_date: NaiveDate::from_ymd_opt(2027, 6, 30),
        created_at: december(7),
        updated_at: december(7),
        closed_at: None,
        labels: vec![],
        created_by_email: false,
    }
}

/// `work_item`, for a test that does not read its id.
pub fn any_work_item() -> WorkItem {
    work_item(made_up_id())
}

pub trait WorkItemBuilder {
    fn labelled(self, labels: &[&str]) -> Self;
    fn closed_on(self, closed_at: DateTime<Utc>) -> Self;
    fn last_touched_on(self, updated_at: DateTime<Utc>) -> Self;
    fn created_by_email(self) -> Self;
    fn in_project(self, project_path: &str) -> Self;
    fn planned_in(self, iteration: Iteration) -> Self;
    fn due_on(self, due_date: NaiveDate) -> Self;
    fn without_due_date(self) -> Self;
}

impl WorkItemBuilder for WorkItem {
    fn labelled(mut self, labels: &[&str]) -> Self {
        self.labels = labels.iter().copied().map(Label::from).collect();
        self
    }

    fn closed_on(mut self, closed_at: DateTime<Utc>) -> Self {
        self.state = "closed".to_string();
        self.closed_at = Some(closed_at);
        self
    }

    fn last_touched_on(mut self, updated_at: DateTime<Utc>) -> Self {
        self.updated_at = updated_at;
        self
    }

    fn created_by_email(mut self) -> Self {
        self.created_by_email = true;
        self
    }

    fn in_project(mut self, project_path: &str) -> Self {
        self.project_path = project_path.to_string();
        self
    }

    fn planned_in(mut self, iteration: Iteration) -> Self {
        self.iteration = Some(iteration);
        self
    }

    fn due_on(mut self, due_date: NaiveDate) -> Self {
        self.due_date = Some(due_date);
        self
    }

    fn without_due_date(mut self) -> Self {
        self.due_date = None;
        self
    }
}

/// The work item with no label change, merge request, feature or client.
pub fn without_history(work_item: &WorkItem) -> WorkItemWithHistory<'_> {
    WorkItemWithHistory {
        work_item,
        label_changes: vec![],
        merge_requests: vec![],
        feature_ids: vec![],
        client_key: None,
    }
}
