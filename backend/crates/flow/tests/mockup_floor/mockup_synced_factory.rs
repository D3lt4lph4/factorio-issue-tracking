//! What the synchronisation would have read for the mock-up: its open issues, and the closed ones behind its counts.

use chrono::{NaiveDate, TimeZone, Utc};
use factory_domain::feature_membership::FeatureMembership;
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::merge_request::MergeRequest;
use factory_domain::synced_factory::SyncedFactory;
use factory_domain::work_item::WorkItem;

use crate::mockup_features::{
    BILLING_FEATURE_ID, ERP_FEATURE_ID, PORTAL_FEATURE_ID, mockup_features,
};
use crate::mockup_instants::{now, working_days_before};
use crate::mockup_issues::{MockupIssue, MockupMergeRequest, mockup_issues};

pub fn mockup_synced_factory() -> SyncedFactory {
    let mut synced_factory = SyncedFactory {
        features: mockup_features(),
        ..SyncedFactory::default()
    };
    for mockup_issue in mockup_issues() {
        add_issue(&mut synced_factory, &mockup_issue);
    }
    add_released_work_items(&mut synced_factory);
    add_work_items_closed_without_development(&mut synced_factory);
    synced_factory
}

fn add_issue(synced_factory: &mut SyncedFactory, mockup_issue: &MockupIssue) {
    synced_factory.work_items.push(WorkItem {
        assignees: vec![mockup_issue.assignee.to_string()],
        ..work_item(mockup_issue.id, mockup_issue.title, mockup_issue.step_label)
    });
    synced_factory.label_changes.push(LabelChange {
        work_item_id: mockup_issue.id,
        label: mockup_issue.step_label.to_string(),
        action: LabelAction::Added,
        changed_at: working_days_before(mockup_issue.days_in_step),
    });
    synced_factory
        .feature_memberships
        .extend(mockup_issue.feature_id.map(|feature_id| FeatureMembership {
            work_item_id: mockup_issue.id,
            feature_id,
        }));
    for mockup_merge_request in &mockup_issue.mockup_merge_requests {
        let merge_request_id = 1001 + synced_factory.merge_requests.len() as i64;
        synced_factory.merge_requests.push(merge_request(
            merge_request_id,
            mockup_issue,
            mockup_merge_request,
        ));
    }
}

/// 3 of the billing connector, 1 of the client portal, 2 of the ERP sync.
fn add_released_work_items(synced_factory: &mut SyncedFactory) {
    for (work_item_id, feature_id) in [
        (101, BILLING_FEATURE_ID),
        (102, BILLING_FEATURE_ID),
        (103, BILLING_FEATURE_ID),
        (104, PORTAL_FEATURE_ID),
        (105, ERP_FEATURE_ID),
        (106, ERP_FEATURE_ID),
    ] {
        synced_factory
            .work_items
            .push(closed_work_item(work_item_id, "dev::to-release"));
        synced_factory.feature_memberships.push(FeatureMembership {
            work_item_id,
            feature_id,
        });
    }
}

fn add_work_items_closed_without_development(synced_factory: &mut SyncedFactory) {
    for work_item_id in [150, 151] {
        synced_factory
            .work_items
            .push(closed_work_item(work_item_id, "functional::no-dev"));
    }
}

fn closed_work_item(id: i64, label: &str) -> WorkItem {
    WorkItem {
        state: "closed".to_string(),
        closed_at: Some(working_days_before(3)),
        ..work_item(id, "Closed earlier", label)
    }
}

fn work_item(id: i64, title: &str, label: &str) -> WorkItem {
    WorkItem {
        id,
        iid: id,
        project_path: "acme/connectors".to_string(),
        title: title.to_string(),
        description: None,
        state: "opened".to_string(),
        web_url: format!("https://gitlab.example/acme/connectors/-/issues/{id}"),
        assignees: vec![],
        iteration: None,
        start_date: None,
        due_date: NaiveDate::from_ymd_opt(2027, 6, 30),
        created_at: Utc.with_ymd_and_hms(2026, 9, 1, 0, 0, 0).unwrap(),
        updated_at: now(),
        closed_at: None,
        labels: vec![label.to_string()],
        created_by_email: false,
    }
}

fn merge_request(
    id: i64,
    mockup_issue: &MockupIssue,
    mockup_merge_request: &MockupMergeRequest,
) -> MergeRequest {
    let repository = mockup_merge_request.repository;
    MergeRequest {
        id,
        iid: id,
        repository: repository.to_string(),
        work_item_id: Some(mockup_issue.id),
        title: mockup_issue.title.to_string(),
        state: "opened".to_string(),
        web_url: format!("https://gitlab.example/acme/{repository}/-/merge_requests/{id}"),
        reviewers: mockup_merge_request
            .reviewer
            .iter()
            .map(|reviewer| reviewer.to_string())
            .collect(),
        created_at: now(),
        updated_at: now(),
        merged_at: None,
    }
}
