use crate::aggregates::synced_work_item::label_change::LabelChange;

/// A label change with the id of the synced work item that holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct LabelChangeOfWorkItem {
    pub work_item_id: i64,
    pub label_change: LabelChange,
}
