//! Each work item with where it is on the floor: every part of the floor snapshot is derived from these.

use crate::aggregates::synced_work_item::label_change::LabelChange;
use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::floor_plan::FloorConfiguration;
use chrono::{DateTime, Utc};

use crate::computed::line_of_work_item::work_item_state::is_open;
use crate::computed::place_of_work_item::released::{closed_on_line, released_from_line};
use crate::computed::place_of_work_item::work_item_position::{
    WorkItemPosition, work_item_position,
};
use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;

/// A work item with where its labels place it, and the line it ended on. The lines are told by their index in the order
/// of the configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct PositionedWorkItem<'a> {
    pub work_item_with_history: WorkItemWithHistory<'a>,
    /// Where its labels place it, open or closed; see `open_work_item_position` for what stands on the floor now.
    pub work_item_position: WorkItemPosition,
    /// The line it was on last, once closed; `None` while open, when it never was at a step or left through an exit.
    pub closed_on_line_index: Option<usize>,
    /// The line whose end released it, in the period of the snapshot; `None` when it was not released.
    pub released_from_line_index: Option<usize>,
}

impl PositionedWorkItem<'_> {
    /// Where the work item stands on the floor; `None` once it is closed.
    pub fn open_work_item_position(&self) -> Option<&WorkItemPosition> {
        is_open(self.work_item_with_history.work_item).then_some(&self.work_item_position)
    }
}

/// One per work item, in the same order. Only the work items closed at or after `released_since` are released; all of
/// them when it is `None`.
pub fn positioned_work_items<'a>(
    floor_configuration: &FloorConfiguration,
    work_items_with_history: Vec<WorkItemWithHistory<'a>>,
    released_since: Option<DateTime<Utc>>,
) -> Vec<PositionedWorkItem<'a>> {
    work_items_with_history
        .into_iter()
        .map(|work_item_with_history: WorkItemWithHistory<'_>| {
            positioned_work_item(floor_configuration, work_item_with_history, released_since)
        })
        .collect()
}

fn positioned_work_item<'a>(
    floor_configuration: &FloorConfiguration,
    work_item_with_history: WorkItemWithHistory<'a>,
    released_since: Option<DateTime<Utc>>,
) -> PositionedWorkItem<'a> {
    let work_item: &WorkItem = work_item_with_history.work_item;
    let label_changes: &Vec<&LabelChange> = &work_item_with_history.label_changes;
    let work_item_position: WorkItemPosition =
        work_item_position(floor_configuration, work_item, label_changes);
    PositionedWorkItem {
        work_item_position,
        closed_on_line_index: closed_on_line(floor_configuration, work_item, label_changes),
        released_from_line_index: released_from_line(
            floor_configuration,
            &work_item_with_history,
            released_since,
        ),
        work_item_with_history,
    }
}
