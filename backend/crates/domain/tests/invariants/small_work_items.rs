//! Every open work item of a small size: every subset of some labels, created by e-mail or not.

use chrono::{DateTime, TimeZone, Utc};
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::served_floor::floor_snapshot::{FloorSnapshot, floor_snapshot};
use factory_domain::computed::served_floor::snapshot_period::SnapshotPeriod;
use factory_domain::computed::synced_floor::SyncedFloor;
use factory_domain::label::Label;

use crate::every_sequence::every_subset;

/// Each has its own id.
pub fn every_small_work_item(labels: &[String]) -> Vec<WorkItem> {
    let mut work_items: Vec<WorkItem> = vec![];
    for carried_labels in every_subset(labels) {
        for created_by_email in [false, true] {
            let id: i64 = work_items.len() as i64 + 1;
            work_items.push(open_work_item(id, &carried_labels, created_by_email));
        }
    }
    work_items
}

fn open_work_item(id: i64, carried_labels: &[String], created_by_email: bool) -> WorkItem {
    WorkItem {
        id,
        iid: id,
        project_path: "acme/product".to_string(),
        title: "A work item".to_string(),
        description: None,
        state: "opened".to_string(),
        web_url: format!("https://gitlab.example/issues/{id}"),
        assignees: vec![],
        iteration: None,
        start_date: None,
        due_date: None,
        created_at: creation_time(),
        updated_at: creation_time(),
        closed_at: None,
        labels: carried_labels
            .iter()
            .map(|label_name: &String| Label::from(label_name.as_str()))
            .collect(),
        created_by_email,
    }
}

/// Any instant will do: no invariant here depends on time.
fn creation_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0).unwrap()
}

/// The floor that the program serves for these work items, none of which has a history.
pub fn floor_snapshot_of(
    floor_configuration: &FloorConfiguration,
    work_items: &[WorkItem],
) -> FloorSnapshot {
    let synced_floor: SyncedFloor = SyncedFloor {
        work_items: work_items.to_vec(),
        ..SyncedFloor::default()
    };
    let snapshot_period: SnapshotPeriod = SnapshotPeriod {
        now: creation_time(),
        released_since: None,
    };
    floor_snapshot(floor_configuration, &synced_floor, &snapshot_period)
}

/// For the message of a failed test.
pub fn readable_work_item(work_item: &WorkItem) -> String {
    let label_names: Vec<&str> = work_item.labels.iter().map(Label::as_str).collect();
    let origin_words: &str = if work_item.created_by_email {
        "created by e-mail"
    } else {
        "not created by e-mail"
    };
    format!(
        "open work item: labels [{}], {origin_words}",
        label_names.join(", ")
    )
}
