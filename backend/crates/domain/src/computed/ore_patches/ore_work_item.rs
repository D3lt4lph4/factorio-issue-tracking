use serde::Serialize;
use ts_rs::TS;

use crate::computed::line_of_work_item::no_line_reason::NoLineReason;
use crate::computed::place_of_work_item::positioned_work_item::PositionedWorkItem;
use crate::computed::place_of_work_item::stray_work_item::{StrayWorkItem, stray_work_item};
use crate::computed::place_of_work_item::work_item_position::WorkItemPosition;

/// An open work item that no line holds, with the reason why.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct OreWorkItem {
    #[serde(flatten)]
    pub stray_work_item: StrayWorkItem,
    pub no_line_reason: NoLineReason,
}

/// `None` for a closed work item and for one that a line holds.
pub fn ore_work_item(positioned_work_item: &PositionedWorkItem) -> Option<OreWorkItem> {
    match positioned_work_item.open_work_item_position() {
        Some(WorkItemPosition::OnNoLine { no_line_reason }) => Some(OreWorkItem {
            stray_work_item: stray_work_item(&positioned_work_item.work_item_with_history),
            no_line_reason: no_line_reason.clone(),
        }),
        _ => None,
    }
}
