use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::label::Label;

/// One label added to or removed from a work item at a point in time; the history of a work item on the lines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LabelChange {
    pub work_item_id: i64,
    pub label: Label,
    pub action: LabelAction,
    pub changed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LabelAction {
    Added,
    Removed,
}
