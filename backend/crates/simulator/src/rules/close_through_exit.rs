use chrono::{DateTime, Utc};
use factory_domain::computed::floor_plan::exit_plan::ExitPlan;
use factory_domain::computed::floor_plan::line_plan::LinePlan;
use factory_domain::computed::floor_plan::step_plan::StepPlan;

use crate::world::World;
use crate::world::random::Random;

/// An issue leaving its line by an exit.
pub struct ExitTaken<'a> {
    pub issue_id: i64,
    pub left_step: &'a StepPlan,
    pub exit: &'a ExitPlan,
    pub left_at: DateTime<Utc>,
}

/// The issue loses its step label, gets the exit label and closes.
pub fn close_through_exit(world: &mut World, exit_taken: &ExitTaken) {
    let ExitTaken {
        issue_id,
        left_step,
        exit,
        left_at,
    }: ExitTaken<'_> = *exit_taken;
    world.remove_label(issue_id, &left_step.label, left_at);
    world.add_label(issue_id, &exit.label, left_at);
    world.close_issue(issue_id, left_at);
}

/// The step an issue leaves by an exit from: any but the last, unless the line has only that one.
pub fn random_step_index_to_leave_from(random: &mut Random, line: &LinePlan) -> usize {
    let step_count_before_last: usize = line.steps.len() - 1;
    random.below(step_count_before_last.max(1))
}
