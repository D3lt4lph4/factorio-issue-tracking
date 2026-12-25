use chrono::{DateTime, Utc};
use factory_domain::label::Label;
use factory_domain::label_change::{LabelAction, LabelChange};

/// The label added to the work item at that instant.
pub fn added(work_item_id: i64, label: &str, changed_at: DateTime<Utc>) -> LabelChange {
    LabelChange {
        work_item_id,
        label: Label::from(label),
        action: LabelAction::Added,
        changed_at,
    }
}
