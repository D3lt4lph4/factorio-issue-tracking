//! Builders of synced work items: a work item together with its label changes, its merge requests and its features.

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use factory_domain::aggregates::synced_work_item::iteration::Iteration;
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::label::Label;

/// Wednesday 16 December 2026, a quarter of a day after the hour of `december(16)`.
pub fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 16, 15, 0, 0).unwrap()
}

/// 9:00 on that day of December 2026.
pub fn december(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, 9, 0, 0).unwrap()
}

/// 9:00 on that day of November 2026.
pub fn november(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, day, 9, 0, 0).unwrap()
}

pub struct WorkItemWithHistory {
    work_item: WorkItem,
    label_changes: Vec<LabelChange>,
    merge_requests: Vec<MergeRequest>,
    feature_ids: Vec<&'static str>,
}

/// An open work item created on 2 November, without label, date or assignee, that passes every check
/// when its title holds a task identifier.
pub fn work_item(id: i64, title: &str) -> WorkItemWithHistory {
    WorkItemWithHistory {
        work_item: WorkItem {
            id,
            iid: id - 100,
            project_path: "acme/product/api".to_string(),
            title: title.to_string(),
            description: Some("Changes the api.".to_string()),
            state: "opened".to_string(),
            web_url: format!("https://gitlab.example/issues/{id}"),
            assignees: vec![],
            iteration: None,
            start_date: None,
            due_date: None,
            created_at: november(2),
            updated_at: december(1),
            closed_at: None,
            labels: vec![],
            created_by_email: false,
        },
        label_changes: vec![],
        merge_requests: vec![],
        feature_ids: vec![],
    }
}

impl WorkItemWithHistory {
    pub fn synced_work_item(self) -> SyncedWorkItem {
        SyncedWorkItem {
            work_item: self.work_item,
            label_changes: self.label_changes,
            merge_requests: self.merge_requests,
            feature_memberships: self
                .feature_ids
                .iter()
                .map(|feature_id: &&str| FeatureMembership {
                    feature_id: feature_id.to_string(),
                })
                .collect(),
        }
    }

    /// Labels carried now whose adding was never read.
    pub fn with_labels(mut self, labels: &[&str]) -> Self {
        self.work_item
            .labels
            .extend(labels.iter().copied().map(Label::from));
        self
    }

    /// The label was added at that instant and is carried from then on.
    pub fn label_added(mut self, label: &str, added_at: DateTime<Utc>) -> Self {
        self.work_item.labels.push(Label::from(label));
        self.push_label_change(label, LabelAction::Added, added_at);
        self
    }

    /// The label was removed at that instant and is no longer carried.
    pub fn label_removed(mut self, label: &str, removed_at: DateTime<Utc>) -> Self {
        self.work_item
            .labels
            .retain(|carried_label: &Label| carried_label.as_str() != label);
        self.push_label_change(label, LabelAction::Removed, removed_at);
        self
    }

    fn push_label_change(
        &mut self,
        label: &str,
        label_action: LabelAction,
        changed_at: DateTime<Utc>,
    ) {
        self.label_changes.push(LabelChange {
            label: Label::from(label),
            action: label_action,
            changed_at,
        });
    }

    pub fn of_feature(mut self, feature_id: &'static str) -> Self {
        self.feature_ids.push(feature_id);
        self
    }

    pub fn with_merge_request(mut self, merge_request: MergeRequest) -> Self {
        self.merge_requests.push(merge_request);
        self
    }

    pub fn in_project(mut self, project_path: &str) -> Self {
        self.work_item.project_path = project_path.to_string();
        self
    }

    pub fn without_description(mut self) -> Self {
        self.work_item.description = None;
        self
    }

    pub fn assigned_to(mut self, assignees: &[&str]) -> Self {
        self.work_item.assignees = assignees
            .iter()
            .map(|name: &&str| name.to_string())
            .collect();
        self
    }

    pub fn due_on(mut self, due_date: NaiveDate) -> Self {
        self.work_item.due_date = Some(due_date);
        self
    }

    pub fn planned_in(mut self, iteration: Iteration) -> Self {
        self.work_item.iteration = Some(iteration);
        self
    }

    pub fn created_by_email(mut self) -> Self {
        self.work_item.created_by_email = true;
        self
    }

    pub fn last_touched_at(mut self, updated_at: DateTime<Utc>) -> Self {
        self.work_item.updated_at = updated_at;
        self
    }

    pub fn in_state(mut self, state: &str) -> Self {
        self.work_item.state = state.to_string();
        self
    }

    pub fn closed_at(mut self, closed_at: DateTime<Utc>) -> Self {
        self.work_item.closed_at = Some(closed_at);
        self.in_state("closed")
    }
}

/// An open merge request without reviewer.
pub fn merge_request(id: i64, repository: &str) -> MergeRequest {
    MergeRequest {
        id,
        iid: id,
        repository: repository.to_string(),
        title: format!("Merge request {id}"),
        state: "opened".to_string(),
        web_url: format!("https://gitlab.example/{repository}/-/merge_requests/{id}"),
        reviewers: vec![],
        created_at: december(1),
        updated_at: december(2),
        merged_at: None,
    }
}
