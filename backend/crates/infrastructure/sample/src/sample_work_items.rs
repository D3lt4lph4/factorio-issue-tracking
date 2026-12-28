use crate::sample_scenario::ReleasedSampleWorkItem;
use crate::sample_scenario::StoredSampleWorkItem;
use chrono::{DateTime, NaiveDate, Utc};
use factory_domain::aggregates::feature::FeatureAtSource;
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::exit_plan::Exit;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::computed::floor_plan::step_plan::Step;
use factory_domain::computed::floor_plan::storage_plan::Storage;
use factory_domain::label::Label;

use crate::sample_scenario::{
    ISSUE_NUMBERS_CLOSED_THROUGH_EXIT, RELEASED, STARTED, STORED, SampleFeature, SampleMergeRequest,
};
use crate::working_days_before::working_days_before;

const PROJECT_PATH: &str = "sample-group/connectors";
/// The GitLab id of a sample work item is this plus its issue number.
const WORK_ITEM_ID_BASE: i64 = 9_000_000_000;
/// The GitLab id of a sample merge request is this plus its number.
const MERGE_REQUEST_ID_BASE: i64 = WORK_ITEM_ID_BASE + 1000;
const WORKING_DAYS_SINCE_CREATION: u32 = 60;
const WORKING_DAYS_SINCE_CLOSING: u32 = 3;
const CLOSED_WORK_ITEM_TITLE: &str = "Closed earlier";
const DUE_DATE: Option<NaiveDate> = NaiveDate::from_ymd_opt(2027, 6, 30);

/// The made-up floor, placed on the steps of `floor_configuration` (items whose line or step is not configured are left out).
/// Every item entered its step the scenario's number of working days before `now`.
pub fn sample_work_items(
    floor_configuration: &FloorConfiguration,
    now: DateTime<Utc>,
) -> Vec<SyncedWorkItem> {
    [
        started_work_items(floor_configuration, now),
        stored_work_items(floor_configuration, now),
        released_work_items(floor_configuration, now),
        work_items_closed_through_exit(floor_configuration, now),
    ]
    .concat()
}

fn started_work_items(
    floor_configuration: &FloorConfiguration,
    now: DateTime<Utc>,
) -> Vec<SyncedWorkItem> {
    let mut started_work_items: Vec<SyncedWorkItem> = Vec::new();
    let mut last_merge_request_number: i64 = 0;
    for started_sample_work_item in STARTED {
        let Some(line): Option<&Line> =
            line_with_key(floor_configuration, started_sample_work_item.line_key)
        else {
            continue;
        };
        let Some(step): Option<&Step> = line.steps.get(started_sample_work_item.step_index) else {
            continue;
        };
        let mut synced_work_item: SyncedWorkItem = LabelledWorkItem {
            issue_number: started_sample_work_item.issue_number,
            title: started_sample_work_item.title,
            main_label: &line.main_label,
            label: &step.label,
            label_added_at: working_days_before(now, started_sample_work_item.working_days_in_step),
            sample_feature: started_sample_work_item.sample_feature,
        }
        .synced_work_item(now);
        synced_work_item.work_item.updated_at = now;
        synced_work_item.work_item.assignees = vec![started_sample_work_item.assignee.to_string()];
        for sample_merge_request in started_sample_work_item.sample_merge_requests {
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

fn stored_work_items(
    floor_configuration: &FloorConfiguration,
    now: DateTime<Utc>,
) -> Vec<SyncedWorkItem> {
    let Some(line): Option<&Line> = line_with_key(floor_configuration, "development") else {
        return vec![];
    };
    let Some(storage): &Option<Storage> = &line.storage else {
        return vec![];
    };
    STORED
        .iter()
        .map(|stored_sample_work_item: &StoredSampleWorkItem| {
            let mut synced_work_item: SyncedWorkItem = LabelledWorkItem {
                issue_number: stored_sample_work_item.issue_number,
                title: stored_sample_work_item.title,
                main_label: &line.main_label,
                label: &storage.label,
                label_added_at: working_days_before(
                    now,
                    stored_sample_work_item.working_days_stored,
                ),
                sample_feature: stored_sample_work_item.sample_feature,
            }
            .synced_work_item(now);
            let work_item: &mut WorkItem = &mut synced_work_item.work_item;
            if let Some(priority) = stored_sample_work_item.priority {
                let priority_label: Label =
                    Label::from(format!("{}{priority}", storage.priority_prefix));
                work_item.labels.push(priority_label);
            }
            work_item.assignees = stored_sample_work_item
                .assignee
                .map(str::to_string)
                .into_iter()
                .collect();
            synced_work_item
        })
        .collect()
}

fn released_work_items(
    floor_configuration: &FloorConfiguration,
    now: DateTime<Utc>,
) -> Vec<SyncedWorkItem> {
    let Some(line): Option<&Line> = line_with_key(floor_configuration, "development") else {
        return vec![];
    };
    let Some(last_step): Option<&Step> = line.steps.last() else {
        return vec![];
    };
    RELEASED
        .iter()
        .map(|released_sample_work_item: &ReleasedSampleWorkItem| {
            LabelledWorkItem {
                issue_number: released_sample_work_item.issue_number,
                title: CLOSED_WORK_ITEM_TITLE,
                main_label: &line.main_label,
                label: &last_step.label,
                label_added_at: working_days_before(now, WORKING_DAYS_SINCE_CLOSING),
                sample_feature: Some(released_sample_work_item.sample_feature),
            }
            .closed_synced_work_item(now)
        })
        .collect()
}

fn work_items_closed_through_exit(
    floor_configuration: &FloorConfiguration,
    now: DateTime<Utc>,
) -> Vec<SyncedWorkItem> {
    let Some(line): Option<&Line> = line_with_key(floor_configuration, "functional") else {
        return vec![];
    };
    let Some(first_exit): Option<&Exit> = line.exits.first() else {
        return vec![];
    };
    ISSUE_NUMBERS_CLOSED_THROUGH_EXIT
        .iter()
        .map(|issue_number: &i64| {
            LabelledWorkItem {
                issue_number: *issue_number,
                title: CLOSED_WORK_ITEM_TITLE,
                main_label: &line.main_label,
                label: &first_exit.label,
                label_added_at: working_days_before(now, WORKING_DAYS_SINCE_CLOSING),
                sample_feature: None,
            }
            .closed_synced_work_item(now)
        })
        .collect()
}

fn line_with_key<'a>(
    floor_configuration: &'a FloorConfiguration,
    line_key: &str,
) -> Option<&'a Line> {
    floor_configuration
        .lines
        .iter()
        .find(|line: &&Line| line.key == line_key)
}

/// A sample work item carrying the main label of its line, since it was created, and the label of its step, storage or exit.
struct LabelledWorkItem<'a> {
    issue_number: i64,
    title: &'a str,
    main_label: &'a Label,
    label: &'a Label,
    label_added_at: DateTime<Utc>,
    sample_feature: Option<SampleFeature>,
}

impl LabelledWorkItem<'_> {
    /// As a sync would save it: open, nobody assigned, no merge request, last touched when it got its label.
    fn synced_work_item(&self, now: DateTime<Utc>) -> SyncedWorkItem {
        let issue_number: i64 = self.issue_number;
        let work_item_id: i64 = WORK_ITEM_ID_BASE + issue_number;
        let created_at: DateTime<Utc> = working_days_before(now, WORKING_DAYS_SINCE_CREATION);
        SyncedWorkItem {
            work_item: WorkItem {
                id: work_item_id,
                iid: issue_number,
                project_path: PROJECT_PATH.to_string(),
                title: format!("TASK-{issue_number} {}", self.title),
                description: None,
                state: "opened".to_string(),
                web_url: format!("https://gitlab.example/{PROJECT_PATH}/-/issues/{issue_number}"),
                assignees: vec![],
                iteration: None,
                start_date: None,
                due_date: DUE_DATE,
                created_at,
                updated_at: self.label_added_at,
                closed_at: None,
                labels: vec![self.main_label.clone(), self.label.clone()],
                created_by_email: false,
            },
            features: self
                .sample_feature
                .map(feature_at_source)
                .into_iter()
                .collect(),
            label_changes: vec![
                LabelChange {
                    work_item_id,
                    label: self.main_label.clone(),
                    action: LabelAction::Added,
                    changed_at: created_at,
                },
                LabelChange {
                    work_item_id,
                    label: self.label.clone(),
                    action: LabelAction::Added,
                    changed_at: self.label_added_at,
                },
            ],
            merge_requests: vec![],
        }
    }

    /// The same, closed as soon as it got its label.
    fn closed_synced_work_item(&self, now: DateTime<Utc>) -> SyncedWorkItem {
        let mut synced_work_item: SyncedWorkItem = self.synced_work_item(now);
        synced_work_item.work_item.state = "closed".to_string();
        synced_work_item.work_item.closed_at = Some(self.label_added_at);
        synced_work_item
    }
}

fn feature_at_source(sample_feature: SampleFeature) -> FeatureAtSource {
    let (source_ref, title): (&str, &str) = match sample_feature {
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
    let repository: String = format!("sample-group/{}", sample_merge_request.repository);
    let reviewer: Option<&str> = sample_merge_request.reviewer;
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
    use factory_domain::aggregates::floor_configuration::factory_flow::FactoryFlow;
    use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
    use factory_domain::aggregates::floor_configuration::shipping::Shipping;
    use factory_domain::computed::floor_plan::factory_plan::Factory;
    use factory_domain::computed::floor_plan::feature_source_plan::FeatureSource;
    use factory_domain::computed::floor_plan::line_destination::LineDestination;
    use factory_domain::computed::floor_plan::line_plan::Line;
    use factory_domain::computed::floor_plan::storage_plan::Storage;
    use factory_domain::computed::floor_plan::zone::Zone;

    use super::*;

    fn floor_configuration(lines: Vec<Line>) -> FloorConfiguration {
        FloorConfiguration {
            gitlab: GitlabScope::default(),
            feature_source: FeatureSource::Epic,
            factories: vec![Factory {
                name: "Main".to_string(),
                zone: Zone {
                    column_number: 1,
                    row_number: 1,
                },
                flows: FactoryFlow::Right,
            }],
            lines,
            main_label_priority: vec![],
            checks: vec![],
            ore_factory_name: None,
            clients: vec![],
        }
    }

    /// The development line without a step: only its storage, if any, can hold work items.
    fn development_line(storage: Option<Storage>) -> Line {
        Line {
            key: "development".to_string(),
            name: "Development".to_string(),
            factory_name: "Main".to_string(),
            steps: vec![],
            exits: vec![],
            storage,
            main_label: Label::from("cat::development"),
            only: None,
            group: None,
            parked_tanks: vec![],
            ships_by: Shipping::Rocket,
            destination: LineDestination::EndsAt {
                final_state: "released".to_string(),
            },
        }
    }

    fn stored_work_items() -> Vec<SyncedWorkItem> {
        let storage: Storage = Storage {
            name: "Backlog".to_string(),
            label: Label::from("dev::backlog"),
            capacity: None,
            priority_prefix: "priority::".to_string(),
        };
        let now: DateTime<Utc> = Utc.with_ymd_and_hms(2026, 12, 14, 9, 0, 0).unwrap();
        sample_work_items(
            &floor_configuration(vec![development_line(Some(storage))]),
            now,
        )
    }

    #[test]
    fn the_development_storage_gets_forty_work_items() {
        assert_eq!(stored_work_items().len(), 40);
    }

    #[test]
    fn every_stored_work_item_carries_the_main_label_of_its_line_and_the_storage_label() {
        assert!(
            stored_work_items()
                .iter()
                .all(|stored_work_item: &SyncedWorkItem| {
                    stored_work_item.work_item.labels[..2]
                        == [Label::from("cat::development"), Label::from("dev::backlog")]
                })
        );
    }

    #[test]
    fn some_stored_work_items_have_no_priority_label() {
        assert!(
            stored_work_items()
                .iter()
                .any(|stored_work_item: &SyncedWorkItem| {
                    !stored_work_item
                        .work_item
                        .labels
                        .iter()
                        .any(|label: &Label| label.as_str().starts_with("priority::"))
                })
        );
    }

    #[test]
    fn some_stored_work_items_have_a_priority_label() {
        assert!(
            stored_work_items()
                .iter()
                .any(|stored_work_item: &SyncedWorkItem| {
                    stored_work_item
                        .work_item
                        .labels
                        .contains(&Label::from("priority::1"))
                })
        );
    }

    #[test]
    fn a_line_without_a_storage_stores_nothing() {
        let floor_configuration: FloorConfiguration =
            floor_configuration(vec![development_line(None)]);
        assert!(sample_work_items(&floor_configuration, Utc::now()).is_empty());
    }

    #[test]
    fn a_floor_without_lines_gets_no_sample_work_item() {
        assert!(sample_work_items(&floor_configuration(vec![]), Utc::now()).is_empty());
    }
}
