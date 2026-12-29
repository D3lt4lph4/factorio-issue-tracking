use chrono::{DateTime, Utc};

use crate::label::Label;

/// One label added to or removed from a work item at a point in time; the history of a work item on the lines.
#[derive(Debug, Clone, PartialEq)]
pub struct LabelChange {
    pub work_item_id: i64,
    pub label: Label,
    pub action: LabelAction,
    pub changed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelAction {
    Added,
    Removed,
}
