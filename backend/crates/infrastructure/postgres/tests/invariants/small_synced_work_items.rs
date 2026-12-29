//! Every way a sync saves a work item with one label change, one merge request or none, and every such row alone, of a work
//! item that may be kept or never is.

use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::ReadingOfWorkItem;
use factory_domain::label::Label;

use crate::floor_write::{FloorWrite, any_moment};

/// The work items that may be kept.
pub const WORK_ITEM_IDS: [i64; 2] = [1, 2];
/// Of no work item.
pub const WORK_ITEM_ID_NEVER_KEPT: i64 = 3;
/// The same merge request whichever work item is read, so that both can hold it.
const MERGE_REQUEST_ID: i64 = 10;

/// Each work item read with a label change and without, and a label change alone of each work item and of one never kept.
pub fn every_write_of_a_label_change() -> Vec<FloorWrite> {
    let readings_with_a_label_change: Vec<ReadingOfWorkItem> = WORK_ITEM_IDS
        .map(|work_item_id: i64| ReadingOfWorkItem {
            label_changes: vec![label_change()],
            ..bare_reading(work_item_id)
        })
        .to_vec();
    every_reading_and_row_alone(
        readings_with_a_label_change,
        |work_item_id: i64| -> FloorWrite { FloorWrite::LabelChangeOf { work_item_id } },
    )
}

/// Each work item read with a merge request and without, and a merge request alone of each work item and of one never kept.
pub fn every_write_of_a_merge_request() -> Vec<FloorWrite> {
    let readings_with_a_merge_request: Vec<ReadingOfWorkItem> = WORK_ITEM_IDS
        .map(|work_item_id: i64| ReadingOfWorkItem {
            merge_requests: vec![merge_request()],
            ..bare_reading(work_item_id)
        })
        .to_vec();
    every_reading_and_row_alone(
        readings_with_a_merge_request,
        |work_item_id: i64| -> FloorWrite { FloorWrite::MergeRequestOf { work_item_id } },
    )
}

/// These readings, those of the same work items with nothing read about them, and the row alone of every work item.
fn every_reading_and_row_alone(
    readings_of_work_items: Vec<ReadingOfWorkItem>,
    row_alone_of: impl Fn(i64) -> FloorWrite,
) -> Vec<FloorWrite> {
    let bare_readings: Vec<ReadingOfWorkItem> = WORK_ITEM_IDS.map(bare_reading).to_vec();
    let mut floor_writes: Vec<FloorWrite> = [readings_of_work_items, bare_readings]
        .concat()
        .into_iter()
        .map(|reading_of_work_item: ReadingOfWorkItem| {
            FloorWrite::ReadingOfWorkItem(Box::new(reading_of_work_item))
        })
        .collect();
    floor_writes.extend(WORK_ITEM_IDS.map(&row_alone_of));
    floor_writes.push(row_alone_of(WORK_ITEM_ID_NEVER_KEPT));
    floor_writes
}

/// The work item with nothing read about it but the features it belongs to.
pub fn reading_in_features(work_item_id: i64, feature_ids: &[&str]) -> ReadingOfWorkItem {
    ReadingOfWorkItem {
        features: feature_ids
            .iter()
            .map(|feature_id: &&str| Feature {
                id: feature_id.to_string(),
                title: "A feature".to_string(),
                web_url: None,
                state: None,
            })
            .collect(),
        ..bare_reading(work_item_id)
    }
}

fn bare_reading(work_item_id: i64) -> ReadingOfWorkItem {
    ReadingOfWorkItem {
        work_item: WorkItem {
            id: work_item_id,
            iid: work_item_id,
            project_path: "example-group/connectors".to_string(),
            title: "A work item".to_string(),
            description: None,
            state: "opened".to_string(),
            web_url: "https://gitlab.example/issues".to_string(),
            assignees: vec![],
            iteration: None,
            start_date: None,
            due_date: None,
            created_at: any_moment(),
            updated_at: any_moment(),
            closed_at: None,
            labels: vec![],
            created_by_email: false,
        },
        label_changes: vec![],
        merge_requests: vec![],
        features: vec![],
    }
}

fn label_change() -> LabelChange {
    LabelChange {
        label: Label::from("place::step"),
        action: LabelAction::Added,
        changed_at: any_moment(),
    }
}

fn merge_request() -> MergeRequest {
    MergeRequest {
        id: MERGE_REQUEST_ID,
        iid: MERGE_REQUEST_ID,
        repository: "example-group/api".to_string(),
        title: "A merge request".to_string(),
        state: "opened".to_string(),
        web_url: "https://gitlab.example/merge_requests".to_string(),
        reviewers: vec![],
        created_at: any_moment(),
        updated_at: any_moment(),
        merged_at: None,
    }
}
