use chrono::{DateTime, Utc};

use crate::computed::place_of_work_item::step_address::StepAddress;
use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;
use crate::computed::stations::work_item_at_step::WorkItemAtStep;

/// The work item at the first step of the first line since that instant, carrying the label of no other step.
pub fn at_first_step<'a>(
    work_item_with_history: &'a WorkItemWithHistory,
    entered_at: DateTime<Utc>,
) -> WorkItemAtStep<'a> {
    WorkItemAtStep {
        work_item_with_history,
        step_address: StepAddress {
            line_index: 0,
            step_index: 0,
        },
        entered_at,
        several_steps: false,
    }
}
