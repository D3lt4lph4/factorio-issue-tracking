//! What the synchronisation would have read for the mock-up: its open issues, and the closed ones behind its counts.

use chrono::{NaiveDate, TimeZone, Utc};
use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::floor_plan::exit_plan::ExitPlan;
use factory_domain::computed::floor_plan::line_plan::LinePlan;
use factory_domain::computed::floor_plan::step_plan::StepPlan;
use factory_domain::computed::synced_floor::SyncedFloor;
use factory_domain::label::Label;

use crate::mockup_features::{
    BILLING_FEATURE_ID, ERP_FEATURE_ID, PORTAL_FEATURE_ID, mockup_features,
};
use crate::mockup_floor_plan::mockup_floor_plan;
use crate::mockup_instants::{now, working_days_before};
use crate::mockup_issues::{MockupIssue, MockupMergeRequest, mockup_issues};

/// The mock-up shows no merge request number: they are numbered from here.
const FIRST_MERGE_REQUEST_ID: i64 = 1001;

pub fn mockup_synced_floor() -> SyncedFloor {
    let mut synced_floor: SyncedFloor = SyncedFloor {
        features: mockup_features(),
        ..SyncedFloor::default()
    };
    for mockup_issue in mockup_issues() {
        add_issue(&mut synced_floor, &mockup_issue);
    }
    add_released_work_items(&mut synced_floor);
    add_work_items_closed_without_development(&mut synced_floor);
    synced_floor
}

fn add_issue(synced_floor: &mut SyncedFloor, mockup_issue: &MockupIssue) {
    synced_floor.work_items.push(WorkItem {
        assignees: vec![mockup_issue.assignee.to_string()],
        ..work_item(mockup_issue.id, mockup_issue.title, mockup_issue.step_label)
    });
    synced_floor.label_changes.push(LabelChange {
        work_item_id: mockup_issue.id,
        label: Label::from(mockup_issue.step_label),
        action: LabelAction::Added,
        changed_at: working_days_before(mockup_issue.days_in_step),
    });
    synced_floor
        .feature_memberships
        .extend(
            mockup_issue
                .feature_id
                .map(|feature_id: &str| FeatureMembership {
                    work_item_id: mockup_issue.id,
                    feature_id: feature_id.to_string(),
                }),
        );
    for mockup_merge_request in &mockup_issue.mockup_merge_requests {
        let merge_request_id: i64 =
            FIRST_MERGE_REQUEST_ID + synced_floor.merge_requests.len() as i64;
        synced_floor.merge_requests.push(merge_request(
            merge_request_id,
            mockup_issue,
            mockup_merge_request,
        ));
    }
}

/// 3 of the billing connector, 1 of the client portal, 2 of the ERP sync.
fn add_released_work_items(synced_floor: &mut SyncedFloor) {
    for (work_item_id, feature_id) in [
        (101, BILLING_FEATURE_ID),
        (102, BILLING_FEATURE_ID),
        (103, BILLING_FEATURE_ID),
        (104, PORTAL_FEATURE_ID),
        (105, ERP_FEATURE_ID),
        (106, ERP_FEATURE_ID),
    ] {
        synced_floor
            .work_items
            .push(closed_work_item(work_item_id, "dev::to-release"));
        synced_floor.feature_memberships.push(FeatureMembership {
            work_item_id,
            feature_id: feature_id.to_string(),
        });
    }
}

fn add_work_items_closed_without_development(synced_floor: &mut SyncedFloor) {
    for work_item_id in [150, 151] {
        synced_floor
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
        labels: vec![main_label_beside(label), Label::from(label)],
        created_by_email: false,
    }
}

/// The main label of the line that has this step or exit label.
fn main_label_beside(step_or_exit_label: &str) -> Label {
    let label: Label = Label::from(step_or_exit_label);
    let floor_plan: FloorPlan = mockup_floor_plan();
    let line: &LinePlan = floor_plan
        .lines
        .iter()
        .find(|line: &&LinePlan| {
            line.steps.iter().any(|step: &StepPlan| step.label == label)
                || line.exits.iter().any(|exit: &ExitPlan| exit.label == label)
        })
        .unwrap();
    line.main_label.clone()
}

fn merge_request(
    id: i64,
    mockup_issue: &MockupIssue,
    mockup_merge_request: &MockupMergeRequest,
) -> MergeRequest {
    let repository: &str = mockup_merge_request.repository;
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
            .map(|reviewer: &&str| reviewer.to_string())
            .collect(),
        created_at: now(),
        updated_at: now(),
        merged_at: None,
    }
}
