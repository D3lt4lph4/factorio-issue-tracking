use chrono::{DateTime, NaiveDate, Utc};
use factory_domain::factory::Factory;
use factory_domain::feature::FeatureAtSource;
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::line::Line;
use factory_domain::merge_request::MergeRequest;
use factory_domain::synced_work_item::SyncedWorkItem;
use factory_domain::work_item::WorkItem;

use crate::sample_scenario::{
    CLOSED_THROUGH_EXIT, RELEASED, STARTED, STORED, SampleFeature, SampleMergeRequest,
};
use crate::working_days_before::working_days_before;

const PROJECT: &str = "sample-group/connectors";
/// The GitLab id of a sample work item is this plus its issue number.
const WORK_ITEM_ID_BASE: i64 = 9_000_000_000;
/// The GitLab id of a sample merge request is this plus its number.
const MERGE_REQUEST_ID_BASE: i64 = WORK_ITEM_ID_BASE + 1000;
const WORKING_DAYS_SINCE_CREATION: u32 = 60;
const WORKING_DAYS_SINCE_CLOSING: u32 = 3;
const CLOSED_WORK_ITEM_TITLE: &str = "Closed earlier";
const DUE_DATE: Option<NaiveDate> = NaiveDate::from_ymd_opt(2027, 6, 30);

/// The made-up floor, placed on the steps of `factory` (items whose line or step is not configured are left out).
/// Every item entered its step the scenario's number of working days before `now`.
pub fn sample_work_items(factory: &Factory, now: DateTime<Utc>) -> Vec<SyncedWorkItem> {
    [
        started_work_items(factory, now),
        stored_work_items(factory, now),
        released_work_items(factory, now),
        work_items_closed_through_exit(factory, now),
    ]
    .concat()
}

fn started_work_items(factory: &Factory, now: DateTime<Utc>) -> Vec<SyncedWorkItem> {
    let mut started_work_items = Vec::new();
    let mut last_merge_request_number = 0;
    for started in STARTED {
        let line = line_with_key(factory, started.line_key);
        let Some(step) = line.and_then(|line| line.steps.get(started.step_index)) else {
            continue;
        };
        let mut synced_work_item = LabelledWorkItem {
            issue_number: started.issue_number,
            title: started.title,
            label: &step.label,
            label_added_at: working_days_before(now, started.working_days_in_step),
            feature: started.feature,
        }
        .synced(now);
        synced_work_item.work_item.updated_at = now;
        synced_work_item.work_item.assignees = vec![started.assignee.to_string()];
        for sample_merge_request in started.merge_requests {
            last_merge_request_number += 1;
            synced_work_item.merge_requests.push(MergeRequest {
                work_item_id: Some(synced_work_item.work_item.id),
                ..merge_request(sample_merge_request, last_merge_request_number, now)
            });
        }
        started_work_items.push(synced_work_item);
    }
    started_work_items
}

fn stored_work_items(factory: &Factory, now: DateTime<Utc>) -> Vec<SyncedWorkItem> {
    let line = line_with_key(factory, "development");
    let Some(storage) = line.and_then(|line| line.storage.as_ref()) else {
        return vec![];
    };
    STORED
        .iter()
        .map(|stored| {
            let mut synced_work_item = LabelledWorkItem {
                issue_number: stored.issue_number,
                title: stored.title,
                label: &storage.label,
                label_added_at: working_days_before(now, stored.working_days_stored),
                feature: stored.feature,
            }
            .synced(now);
            let work_item = &mut synced_work_item.work_item;
            if let Some(priority) = stored.priority {
                let priority_label = format!("{}{priority}", storage.priority_prefix);
                work_item.labels.push(priority_label);
            }
            work_item.assignees = stored.assignee.map(str::to_string).into_iter().collect();
            synced_work_item
        })
        .collect()
}

fn released_work_items(factory: &Factory, now: DateTime<Utc>) -> Vec<SyncedWorkItem> {
    let line = line_with_key(factory, "development");
    let Some(last_step) = line.and_then(|line| line.steps.last()) else {
        return vec![];
    };
    RELEASED
        .iter()
        .map(|released| {
            LabelledWorkItem {
                issue_number: released.issue_number,
                title: CLOSED_WORK_ITEM_TITLE,
                label: &last_step.label,
                label_added_at: working_days_before(now, WORKING_DAYS_SINCE_CLOSING),
                feature: Some(released.feature),
            }
            .synced_and_closed(now)
        })
        .collect()
}

fn work_items_closed_through_exit(factory: &Factory, now: DateTime<Utc>) -> Vec<SyncedWorkItem> {
    let line = line_with_key(factory, "functional");
    let Some(first_exit) = line.and_then(|line| line.exits.first()) else {
        return vec![];
    };
    CLOSED_THROUGH_EXIT
        .iter()
        .map(|issue_number| {
            LabelledWorkItem {
                issue_number: *issue_number,
                title: CLOSED_WORK_ITEM_TITLE,
                label: &first_exit.label,
                label_added_at: working_days_before(now, WORKING_DAYS_SINCE_CLOSING),
                feature: None,
            }
            .synced_and_closed(now)
        })
        .collect()
}

fn line_with_key<'a>(factory: &'a Factory, line_key: &str) -> Option<&'a Line> {
    factory.lines.iter().find(|line| line.key == line_key)
}

/// A sample work item carrying one label, that of its step, storage or exit.
struct LabelledWorkItem<'a> {
    issue_number: i64,
    title: &'a str,
    label: &'a str,
    label_added_at: DateTime<Utc>,
    feature: Option<SampleFeature>,
}

impl LabelledWorkItem<'_> {
    /// As a sync would save it: open, nobody assigned, no merge request, last touched when it got its label.
    fn synced(&self, now: DateTime<Utc>) -> SyncedWorkItem {
        let issue_number = self.issue_number;
        let work_item_id = WORK_ITEM_ID_BASE + issue_number;
        SyncedWorkItem {
            work_item: WorkItem {
                id: work_item_id,
                iid: issue_number,
                project_path: PROJECT.to_string(),
                title: format!("TASK-{issue_number} {}", self.title),
                description: None,
                state: "opened".to_string(),
                web_url: format!("https://gitlab.example/{PROJECT}/-/issues/{issue_number}"),
                assignees: vec![],
                iteration: None,
                start_date: None,
                due_date: DUE_DATE,
                created_at: working_days_before(now, WORKING_DAYS_SINCE_CREATION),
                updated_at: self.label_added_at,
                closed_at: None,
                labels: vec![self.label.to_string()],
                created_by_email: false,
            },
            features: self.feature.map(feature_at_source).into_iter().collect(),
            label_changes: vec![LabelChange {
                work_item_id,
                label: self.label.to_string(),
                action: LabelAction::Added,
                changed_at: self.label_added_at,
            }],
            merge_requests: vec![],
        }
    }

    /// The same, closed as soon as it got its label.
    fn synced_and_closed(&self, now: DateTime<Utc>) -> SyncedWorkItem {
        let mut synced_work_item = self.synced(now);
        synced_work_item.work_item.state = "closed".to_string();
        synced_work_item.work_item.closed_at = Some(self.label_added_at);
        synced_work_item
    }
}

fn feature_at_source(sample_feature: SampleFeature) -> FeatureAtSource {
    let (source_ref, title) = match sample_feature {
        SampleFeature::Billing => ("sample-billing", "Billing connector"),
        SampleFeature::Portal => ("sample-portal", "Client portal"),
        SampleFeature::Erp => ("sample-erp", "ERP sync"),
    };
    FeatureAtSource {
        source_ref: source_ref.to_string(),
        title: title.to_string(),
        web_url: None,
        state: None,
    }
}

/// An open merge request, linked to no work item yet.
fn merge_request(
    sample_merge_request: &SampleMergeRequest,
    merge_request_number: i64,
    now: DateTime<Utc>,
) -> MergeRequest {
    let repository = format!("sample-group/{}", sample_merge_request.repository);
    let reviewer = sample_merge_request.reviewer;
    MergeRequest {
        id: MERGE_REQUEST_ID_BASE + merge_request_number,
        iid: merge_request_number,
        work_item_id: None,
        title: "Sample merge request".to_string(),
        state: "opened".to_string(),
        web_url: format!(
            "https://gitlab.example/{repository}/-/merge_requests/{merge_request_number}"
        ),
        repository,
        reviewers: reviewer.map(str::to_string).into_iter().collect(),
        created_at: now,
        updated_at: now,
        merged_at: None,
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn the_development_storage_gets_forty_items_with_and_without_a_priority() {
        let mut factory = Factory {
            gitlab: Default::default(),
            feature_source: factory_domain::feature_source::FeatureSource::Epic,
            lines: vec![factory_domain::line::Line {
                key: "development".to_string(),
                name: "Development".to_string(),
                steps: vec![],
                exits: vec![],
                storage: Some(factory_domain::storage::Storage {
                    name: "Backlog".to_string(),
                    label: "dev::backlog".to_string(),
                    capacity: Some(150),
                    priority_prefix: "priority::".to_string(),
                }),
                category: None,
                only: None,
                group: None,
                flows: factory_domain::line::ColumnFlow::Down,
                parked: vec![],
                ships_by: factory_domain::line::Shipping::Rocket,
                destination: factory_domain::line::LineDestination::EndsAt {
                    state: "released".to_string(),
                },
            }],
            checks: vec![],
            ore: false,
            clients: vec![],
        };
        let now = Utc.with_ymd_and_hms(2026, 12, 14, 9, 0, 0).unwrap();
        let stored_work_items = sample_work_items(&factory, now);
        assert_eq!(stored_work_items.len(), 40);
        assert!(
            stored_work_items
                .iter()
                .all(|stored| stored.work_item.labels[0] == "dev::backlog")
        );
        assert!(
            stored_work_items
                .iter()
                .any(|stored| stored.work_item.labels.len() == 1)
        );
        assert!(
            stored_work_items
                .iter()
                .any(|stored| stored.work_item.labels.contains(&"priority::1".to_string()))
        );
        factory.lines[0].storage = None;
        assert!(sample_work_items(&factory, now).is_empty());
    }

    #[test]
    fn no_configured_line_places_nothing() {
        let factory = Factory {
            gitlab: Default::default(),
            feature_source: factory_domain::feature_source::FeatureSource::Epic,
            lines: vec![],
            checks: vec![],
            ore: false,
            clients: vec![],
        };
        assert!(sample_work_items(&factory, Utc::now()).is_empty());
    }
}
