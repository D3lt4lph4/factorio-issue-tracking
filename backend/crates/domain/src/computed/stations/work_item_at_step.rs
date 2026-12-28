//! The open work items at a step, before some are placed in work and the others on the belt.

use crate::computed::place_of_work_item::positioned_work_item::PositionedWorkItem;
use chrono::{DateTime, Utc};

use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;
use crate::computed::place_of_work_item::step_address::StepAddress;
use crate::computed::place_of_work_item::work_item_position::WorkItemPosition;
use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;
use crate::computed::working_time::working_days_between;

/// An open work item at a step since `entered_at`.
#[derive(Debug, Clone, Copy)]
pub struct WorkItemAtStep<'a> {
    pub work_item_with_history: &'a WorkItemWithHistory<'a>,
    pub step_address: StepAddress,
    pub entered_at: DateTime<Utc>,
    /// It carries the labels of two or more steps.
    pub several_steps: bool,
}

impl WorkItemAtStep<'_> {
    /// Working days since the work item entered the step.
    pub fn days_in_step(&self, now: DateTime<Utc>) -> f64 {
        working_days_between(self.entered_at, now)
    }
}

/// In the order of the synced work items.
pub fn work_items_at_step<'a>(
    positioned_floor: &'a PositionedFloor,
    step_address: StepAddress,
) -> impl Iterator<Item = WorkItemAtStep<'a>> {
    positioned_floor.positioned_work_items.iter().filter_map(
        move |positioned_work_item: &PositionedWorkItem<'_>| match positioned_work_item
            .open_work_item_position()
        {
            Some(&WorkItemPosition::AtStep {
                step_address: work_item_step_address,
                entered_at,
                several_steps,
            }) if work_item_step_address == step_address => Some(WorkItemAtStep {
                work_item_with_history: &positioned_work_item.work_item_with_history,
                step_address,
                entered_at,
                several_steps,
            }),
            _ => None,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregates::synced_work_item::work_item::WorkItem;
    use crate::test_fixtures::*;

    #[test]
    fn the_days_in_a_step_are_working_days() {
        let thursday_noon: DateTime<Utc> = december_noon(10);
        let monday_noon: DateTime<Utc> = december_noon(14);
        let work_item: WorkItem = any_work_item();
        let work_item_with_history: WorkItemWithHistory<'_> = without_history(&work_item);
        let work_item_at_step: WorkItemAtStep<'_> =
            at_first_step(&work_item_with_history, thursday_noon);
        assert_eq!(work_item_at_step.days_in_step(monday_noon), 2.0);
    }
}
