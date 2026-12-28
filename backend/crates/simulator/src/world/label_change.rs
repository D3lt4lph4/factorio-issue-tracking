use chrono::{DateTime, Utc};
use factory_domain::aggregates::synced_work_item::label_change::LabelAction;
use factory_domain::label::Label;

/// A label added to or removed from an issue, served as a resource label event.
#[derive(Debug, Clone, PartialEq)]
pub struct LabelChange {
    pub id: i64,
    pub issue_id: i64,
    pub label: Label,
    pub label_action: LabelAction,
    pub changed_at: DateTime<Utc>,
}
