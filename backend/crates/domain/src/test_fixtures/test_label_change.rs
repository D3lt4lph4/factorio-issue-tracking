use crate::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use crate::computed::synced_floor::label_change_of_work_item::LabelChangeOfWorkItem;
use crate::label::Label;
use chrono::{DateTime, Utc};

/// The label added at that instant.
pub fn added(label: &str, changed_at: DateTime<Utc>) -> LabelChange {
    LabelChange {
        label: Label::from(label),
        action: LabelAction::Added,
        changed_at,
    }
}

pub trait LabelChangeBuilder {
    /// As the floor lists it, with the id of the work item that holds it.
    fn of_work_item(self, work_item_id: i64) -> LabelChangeOfWorkItem;
}

impl LabelChangeBuilder for LabelChange {
    fn of_work_item(self, work_item_id: i64) -> LabelChangeOfWorkItem {
        LabelChangeOfWorkItem {
            work_item_id,
            label_change: self,
        }
    }
}
