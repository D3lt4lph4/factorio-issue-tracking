//! Work items as small as a sync can save them, each pointing to itself, to another, or to one that is never kept.

use chrono::{DateTime, TimeZone, Utc};
use factory_domain::aggregates::feature::FeatureAtSource;
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::aggregates::synced_work_item::merge_request::MergeRequest;
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::copying_from_gitlab::reading_of_work_item::SyncedWorkItem;
use factory_domain::label::Label;

use crate::floor_write::FloorWrite;

/// The work items that may be kept.
pub const WORK_ITEM_IDS: [i64; 2] = [1, 2];
/// Of no work item.
pub const WORK_ITEM_ID_NEVER_KEPT: i64 = 3;
/// The same merge request whatever it is linked to, so that saving it again moves it from one work item to another.
const MERGE_REQUEST_ID: i64 = 10;

/// Each work item with a label change of each work item, of one never kept, or with none.
pub fn every_write_of_a_label_change() -> Vec<FloorWrite> {
    every_work_item_with_every_reference(|work_item_id: i64, referred_work_item_id: Option<i64>| {
        SyncedWorkItem {
            label_changes: referred_work_item_id
                .map(label_change_of)
                .into_iter()
                .collect(),
            ..bare_synced_work_item(work_item_id)
        }
    })
}

/// Each work item with a merge request linked to each work item, to one never kept, or to none.
pub fn every_write_of_a_merge_request() -> Vec<FloorWrite> {
    every_work_item_with_every_reference(|work_item_id: i64, referred_work_item_id: Option<i64>| {
        SyncedWorkItem {
            merge_requests: vec![merge_request_linked_to(referred_work_item_id)],
            ..bare_synced_work_item(work_item_id)
        }
    })
}

/// The work item with nothing read about it but the features it belongs to.
pub fn synced_work_item_in_features(
    work_item_id: i64,
    feature_source_refs: &[&str],
) -> SyncedWorkItem {
    SyncedWorkItem {
        features: feature_source_refs
            .iter()
            .map(|source_ref: &&str| FeatureAtSource {
                source_ref: source_ref.to_string(),
                title: "A feature".to_string(),
                web_url: None,
                state: None,
            })
            .collect(),
        ..bare_synced_work_item(work_item_id)
    }
}

fn every_work_item_with_every_reference(
    synced_work_item_of: impl Fn(i64, Option<i64>) -> SyncedWorkItem,
) -> Vec<FloorWrite> {
    let referred_work_item_ids: [Option<i64>; 4] = [
        None,
        Some(WORK_ITEM_IDS[0]),
        Some(WORK_ITEM_IDS[1]),
        Some(WORK_ITEM_ID_NEVER_KEPT),
    ];
    let mut floor_writes: Vec<FloorWrite> = vec![];
    for work_item_id in WORK_ITEM_IDS {
        for referred_work_item_id in referred_work_item_ids {
            floor_writes.push(FloorWrite::SyncedWorkItem(Box::new(synced_work_item_of(
                work_item_id,
                referred_work_item_id,
            ))));
        }
    }
    floor_writes
}

fn any_moment() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0).unwrap()
}

fn bare_synced_work_item(work_item_id: i64) -> SyncedWorkItem {
    SyncedWorkItem {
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
        features: vec![],
        label_changes: vec![],
        merge_requests: vec![],
    }
}

fn label_change_of(work_item_id: i64) -> LabelChange {
    LabelChange {
        work_item_id,
        label: Label::from("place::step"),
        action: LabelAction::Added,
        changed_at: any_moment(),
    }
}

fn merge_request_linked_to(work_item_id: Option<i64>) -> MergeRequest {
    MergeRequest {
        id: MERGE_REQUEST_ID,
        iid: MERGE_REQUEST_ID,
        repository: "example-group/api".to_string(),
        work_item_id,
        title: "A merge request".to_string(),
        state: "opened".to_string(),
        web_url: "https://gitlab.example/merge_requests".to_string(),
        reviewers: vec![],
        created_at: any_moment(),
        updated_at: any_moment(),
        merged_at: None,
    }
}
