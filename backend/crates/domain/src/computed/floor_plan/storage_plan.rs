use serde::Serialize;
use ts_rs::TS;

use crate::label::Label;

/// A tank in front of the first step of a line, where work items that are not started wait:
/// they are not late and do not count as a queue. An item is in it when it carries its label and no step or exit label.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, rename = "Storage")]
pub struct StoragePlan {
    pub name: String,
    pub label: Label,
    /// How many items the storage is meant to hold; it overflows beyond. `None`: no limit is set.
    pub capacity: Option<u32>,
    /// The prefix of the scoped label giving a stored item's priority, for example `priority::` in `priority::1`; a lower number comes first.
    pub priority_prefix: String,
}
