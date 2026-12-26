//! Whether a work item will make its deadline (its due date, or its iteration's end): late, at risk, on track, or no deadline.

use chrono::DateTime;
use chrono::Utc;
use chrono::{Days, NaiveDate};
use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::line_floor::work_item_at_step::WorkItemAtStep;
use crate::next_step::next_step;
use crate::positioned_floor::PositionedFloor;
use crate::step_address::StepAddress;
use crate::working_days::{start_of_day, working_days_between};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WorkItemDeadlineStatus {
    /// The deadline is past.
    Late,
    /// Fewer working days remain than the expected working days still ahead.
    AtRisk,
    OnTrack,
    /// The work item has no due date and no iteration end date.
    NoDeadline,
}

/// The date the work item must be done by: its due date, else its iteration's end date.
pub fn work_item_deadline(work_item: &WorkItem) -> Option<NaiveDate> {
    work_item.due_date.or_else(|| {
        work_item
            .iteration
            .as_ref()
            .and_then(|iteration| iteration.due_date)
    })
}

/// What is left of the current step's expected time, plus every later step along `feeds` until a line that `ends_at`.
pub fn expected_days_ahead(
    floor_configuration: &FloorConfiguration,
    step_address: StepAddress,
    days_in_step: f64,
) -> f64 {
    let mut expected_days_ahead: f64 =
        (step_address.step_in(floor_configuration).expected_days - days_in_step).max(0.0);
    let mut current_step_address: StepAddress = step_address;
    // A validated configuration never loops; the bound only guards an unvalidated one.
    let step_count: usize = StepAddress::all(floor_configuration).count();
    for _ in 0..step_count {
        match next_step(floor_configuration, current_step_address) {
            Some(next_step_address) => {
                expected_days_ahead += next_step_address.step_in(floor_configuration).expected_days;
                current_step_address = next_step_address;
            }
            None => break,
        }
    }
    expected_days_ahead
}

/// A date is past once the day after it has started (UTC). A due date on a weekend leaves the working days up to it.
pub fn work_item_deadline_status(
    positioned_floor: &PositionedFloor,
    work_item_at_step: &WorkItemAtStep,
) -> WorkItemDeadlineStatus {
    let Some(deadline): Option<NaiveDate> =
        work_item_deadline(work_item_at_step.work_item_with_history.work_item)
    else {
        return WorkItemDeadlineStatus::NoDeadline;
    };
    let now: DateTime<Utc> = positioned_floor.snapshot_period.now;
    let end_of_deadline: DateTime<Utc> = start_of_day(deadline + Days::new(1));
    if now >= end_of_deadline {
        return WorkItemDeadlineStatus::Late;
    }
    let expected_days_ahead: f64 = expected_days_ahead(
        positioned_floor.floor_configuration,
        work_item_at_step.step_address,
        work_item_at_step.days_in_step(now),
    );
    if working_days_between(now, end_of_deadline) < expected_days_ahead {
        WorkItemDeadlineStatus::AtRisk
    } else {
        WorkItemDeadlineStatus::OnTrack
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;
    use chrono::{DateTime, Utc};
    use factory_domain::iteration::Iteration;

    fn day_of_december(day: u32) -> NaiveDate {
        december(day).date_naive()
    }

    /// spec (2 + 3 days) feeds dev (4 + 1 days), which ends.
    fn chained_floor_configuration() -> FloorConfiguration {
        floor_configuration(vec![
            line("spec")
                .with_step(step("spec::a").expecting_days(2.0))
                .with_step(step("spec::b").expecting_days(3.0))
                .feeding("dev"),
            line("dev")
                .with_step(step("dev::a").expecting_days(4.0))
                .with_step(step("dev::b").expecting_days(1.0)),
            line("other").with_step(step("other::a").expecting_days(50.0)),
        ])
    }

    /// The address of the step of `chained_floor_configuration` with that label.
    fn step_address(step_label: &str) -> StepAddress {
        let floor_configuration: FloorConfiguration = chained_floor_configuration();
        StepAddress::all(&floor_configuration)
            .find(|step_address| {
                step_address.step_in(&floor_configuration).label.as_str() == step_label
            })
            .unwrap()
    }

    /// The first step of `spec`, the first and the last of `dev`.
    const FIRST_STEP: &str = "spec::a";
    const FOUR_DAY_STEP: &str = "dev::a";
    const LAST_STEP: &str = "dev::b";

    /// The deadline status of a work item that has just entered that step.
    fn deadline_status_on_entering(
        step_label: &str,
        work_item: &WorkItem,
        entered_at: DateTime<Utc>,
    ) -> WorkItemDeadlineStatus {
        let work_item_at_step: WorkItemAtStep<'_> = WorkItemAtStep {
            work_item_with_history: &without_history(work_item),
            step_address: step_address(step_label),
            entered_at,
            several_steps: false,
        };
        deadline_status_at(entered_at, &work_item_at_step)
    }

    fn deadline_status_at(
        now: DateTime<Utc>,
        work_item_at_step: &WorkItemAtStep,
    ) -> WorkItemDeadlineStatus {
        work_item_deadline_status(
            &PositionedFloor::new(
                &chained_floor_configuration(),
                vec![],
                &everything_until(now),
            ),
            work_item_at_step,
        )
    }

    #[test]
    fn the_days_ahead_follow_the_feeds_to_the_end() {
        let floor_configuration: FloorConfiguration = chained_floor_configuration();
        assert_eq!(
            expected_days_ahead(&floor_configuration, step_address(FIRST_STEP), 0.5),
            1.5 + 3.0 + 4.0 + 1.0
        );
        assert_eq!(
            expected_days_ahead(&floor_configuration, step_address(LAST_STEP), 0.0),
            1.0
        );
    }

    #[test]
    fn a_step_beyond_its_expected_time_adds_no_day_ahead() {
        assert_eq!(
            expected_days_ahead(
                &chained_floor_configuration(),
                step_address(FOUR_DAY_STEP),
                9.0
            ),
            1.0
        );
    }

    #[test]
    fn a_work_item_without_any_date_has_no_deadline() {
        let work_item: WorkItem = work_item(1).without_due_date();
        assert_eq!(
            deadline_status_on_entering(LAST_STEP, &work_item, december(8)),
            WorkItemDeadlineStatus::NoDeadline
        );
    }

    #[test]
    fn a_work_item_is_late_once_its_date_is_past() {
        let work_item: WorkItem = work_item(1).due_on(day_of_december(8));
        assert_eq!(
            deadline_status_on_entering(LAST_STEP, &work_item, december(9)),
            WorkItemDeadlineStatus::Late
        );
    }

    #[test]
    fn a_work_item_due_today_with_enough_time_is_on_track() {
        let work_item: WorkItem = work_item(1).due_on(day_of_december(8));
        // Tuesday 00:00, due that Tuesday: one day left and one day expected.
        assert_eq!(
            deadline_status_on_entering(LAST_STEP, &work_item, december(8)),
            WorkItemDeadlineStatus::OnTrack
        );
    }

    #[test]
    fn a_work_item_with_too_little_time_left_is_at_risk() {
        let work_item: WorkItem = work_item(1).due_on(day_of_december(10));
        // Monday noon: 3.5 working days left; 5 days expected ahead from dev::a.
        assert_eq!(
            deadline_status_on_entering(FOUR_DAY_STEP, &work_item, december_noon(7)),
            WorkItemDeadlineStatus::AtRisk
        );
    }

    #[test]
    fn a_due_date_on_a_weekend_leaves_the_time_up_to_friday() {
        let due_on_sunday: WorkItem = work_item(1).due_on(day_of_december(13));
        // Friday 00:00: one working day left, and one expected at the last step.
        let friday: DateTime<Utc> = december(11);
        assert_eq!(
            deadline_status_on_entering(LAST_STEP, &due_on_sunday, friday),
            WorkItemDeadlineStatus::OnTrack
        );
        let work_item_two_days_at_step: WorkItemAtStep<'_> = WorkItemAtStep {
            work_item_with_history: &without_history(&due_on_sunday),
            step_address: step_address(FOUR_DAY_STEP),
            entered_at: december(9),
            several_steps: false,
        };
        assert_eq!(
            deadline_status_at(friday, &work_item_two_days_at_step),
            WorkItemDeadlineStatus::AtRisk
        );
    }

    #[test]
    fn no_working_time_is_left_on_a_weekend_due_date_itself() {
        let due_on_sunday: WorkItem = work_item(1).due_on(day_of_december(13));
        assert_eq!(
            deadline_status_on_entering(LAST_STEP, &due_on_sunday, december_noon(13)),
            WorkItemDeadlineStatus::AtRisk
        );
    }

    #[test]
    fn the_end_of_the_iteration_stands_in_for_a_missing_due_date() {
        let work_item: WorkItem = work_item(1).without_due_date().planned_in(Iteration {
            title: "Sprint".to_string(),
            start_date: None,
            due_date: Some(day_of_december(8)),
        });
        assert_eq!(work_item_deadline(&work_item), Some(day_of_december(8)));
        assert_eq!(
            deadline_status_on_entering(LAST_STEP, &work_item, december(9)),
            WorkItemDeadlineStatus::Late
        );
    }
}
