use crate::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use crate::label::Label;
use chrono::{DateTime, Utc};

/// The label added to the work item at that instant.
pub fn added(work_item_id: i64, label: &str, changed_at: DateTime<Utc>) -> LabelChange {
    LabelChange {
        work_item_id,
        label: Label::from(label),
        action: LabelAction::Added,
        changed_at,
    }
}
