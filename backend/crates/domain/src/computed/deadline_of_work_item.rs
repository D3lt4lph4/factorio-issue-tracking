//! Whether a work item will make its deadline (its due date, or its iteration's end): late, at risk, on track, or no deadline.

use crate::aggregates::synced_work_item::iteration::Iteration;
use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::floor_plan::FloorConfiguration;
use chrono::DateTime;
use chrono::Utc;
use chrono::{Days, NaiveDate};
use serde::Serialize;
use ts_rs::TS;

use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;
use crate::computed::place_of_work_item::step_address::StepAddress;
use crate::computed::stations::next_step::next_step;
use crate::computed::stations::work_item_at_step::WorkItemAtStep;
use crate::computed::working_time::{start_of_day, working_days_between};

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
            .and_then(|iteration: &Iteration| iteration.due_date)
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
    use crate::computed::place_of_work_item::work_item_with_history::WorkItemWithHistory;
    use crate::test_fixtures::*;
    use chrono::{DateTime, Utc};

    fn day_of_december(day: u32) -> NaiveDate {
        december(day).date_naive()
    }

    const FIRST_STEP_LABEL: &str = "spec::draft";
    const FOUR_DAY_STEP_LABEL: &str = "dev::doing";
    const LAST_STEP_LABEL: &str = "dev::release";

    /// spec (2 + 3 days) feeds dev (4 + 1 days), which ends. No step leads to the line `other`.
    fn chained_floor_configuration() -> FloorConfiguration {
        floor_configuration(vec![
            line("spec")
                .with_step(step(FIRST_STEP_LABEL).expecting_days(2.0))
                .with_step(step("spec::validation").expecting_days(3.0))
                .feeding("dev"),
            line("dev")
                .with_step(step(FOUR_DAY_STEP_LABEL).expecting_days(4.0))
                .with_step(step(LAST_STEP_LABEL).expecting_days(1.0)),
            line("other").with_step(step("other::doing").expecting_days(50.0)),
        ])
    }

    /// The address of the step of `chained_floor_configuration` with that label.
    fn step_address(step_label: &str) -> StepAddress {
        let floor_configuration: FloorConfiguration = chained_floor_configuration();
        StepAddress::all(&floor_configuration)
            .find(|step_address: &StepAddress| {
                step_address.step_in(&floor_configuration).label.as_str() == step_label
            })
            .unwrap()
    }

    /// The deadline status of a work item that has just entered that step.
    fn deadline_status_on_entering(
        step_label: &str,
        work_item: &WorkItem,
        entered_at: DateTime<Utc>,
    ) -> WorkItemDeadlineStatus {
        let work_item_with_history: WorkItemWithHistory<'_> = without_history(work_item);
        let work_item_at_step: WorkItemAtStep<'_> = WorkItemAtStep {
            step_address: step_address(step_label),
            ..at_first_step(&work_item_with_history, entered_at)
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
    fn the_days_ahead_are_those_left_at_the_step_and_those_of_every_later_step_along_the_feeds() {
        let days_in_step: f64 = 0.5;
        let days_left_in_step: f64 = 1.5;
        assert_eq!(
            expected_days_ahead(
                &chained_floor_configuration(),
                step_address(FIRST_STEP_LABEL),
                days_in_step
            ),
            days_left_in_step + 3.0 + 4.0 + 1.0
        );
    }

    #[test]
    fn at_the_last_step_of_an_ending_line_only_the_days_of_that_step_are_ahead() {
        let days_in_step: f64 = 0.0;
        assert_eq!(
            expected_days_ahead(
                &chained_floor_configuration(),
                step_address(LAST_STEP_LABEL),
                days_in_step
            ),
            1.0
        );
    }

    #[test]
    fn a_step_beyond_its_expected_time_adds_no_day_ahead() {
        let days_in_step: f64 = 9.0;
        let expected_days_of_last_step: f64 = 1.0;
        assert_eq!(
            expected_days_ahead(
                &chained_floor_configuration(),
                step_address(FOUR_DAY_STEP_LABEL),
                days_in_step
            ),
            expected_days_of_last_step
        );
    }

    #[test]
    fn a_work_item_without_any_date_has_no_deadline() {
        let work_item: WorkItem = any_work_item().without_due_date();
        assert_eq!(
            deadline_status_on_entering(LAST_STEP_LABEL, &work_item, december(8)),
            WorkItemDeadlineStatus::NoDeadline
        );
    }

    #[test]
    fn a_work_item_is_late_once_its_date_is_past() {
        let work_item: WorkItem = any_work_item().due_on(day_of_december(8));
        assert_eq!(
            deadline_status_on_entering(LAST_STEP_LABEL, &work_item, december(9)),
            WorkItemDeadlineStatus::Late
        );
    }

    #[test]
    fn a_work_item_due_today_with_enough_time_is_on_track() {
        let work_item: WorkItem = any_work_item().due_on(day_of_december(8));
        // Tuesday 00:00, due that Tuesday: one day left and one day expected.
        assert_eq!(
            deadline_status_on_entering(LAST_STEP_LABEL, &work_item, december(8)),
            WorkItemDeadlineStatus::OnTrack
        );
    }

    #[test]
    fn a_work_item_with_too_little_time_left_is_at_risk() {
        let work_item: WorkItem = any_work_item().due_on(day_of_december(10));
        // Monday noon: 3.5 working days left; 5 days expected ahead from the four-day step.
        assert_eq!(
            deadline_status_on_entering(FOUR_DAY_STEP_LABEL, &work_item, december_noon(7)),
            WorkItemDeadlineStatus::AtRisk
        );
    }

    #[test]
    fn a_work_item_due_on_a_weekend_is_on_track_when_the_time_up_to_friday_is_enough() {
        let work_item_due_on_sunday: WorkItem = any_work_item().due_on(day_of_december(13));
        // Friday 00:00: one working day left, and one expected at the last step.
        let friday: DateTime<Utc> = december(11);
        assert_eq!(
            deadline_status_on_entering(LAST_STEP_LABEL, &work_item_due_on_sunday, friday),
            WorkItemDeadlineStatus::OnTrack
        );
    }

    #[test]
    fn a_work_item_due_on_a_weekend_is_at_risk_when_the_time_up_to_friday_is_not_enough() {
        let work_item_due_on_sunday: WorkItem = any_work_item().due_on(day_of_december(13));
        let wednesday: DateTime<Utc> = december(9);
        let friday: DateTime<Utc> = december(11);
        // Friday 00:00: one working day left; two more expected at the four-day step, then one at the last.
        let work_item_with_history: WorkItemWithHistory<'_> =
            without_history(&work_item_due_on_sunday);
        let work_item_two_days_at_step: WorkItemAtStep<'_> = WorkItemAtStep {
            step_address: step_address(FOUR_DAY_STEP_LABEL),
            ..at_first_step(&work_item_with_history, wednesday)
        };
        assert_eq!(
            deadline_status_at(friday, &work_item_two_days_at_step),
            WorkItemDeadlineStatus::AtRisk
        );
    }

    #[test]
    fn no_working_time_is_left_on_a_weekend_due_date_itself() {
        let work_item_due_on_sunday: WorkItem = any_work_item().due_on(day_of_december(13));
        assert_eq!(
            deadline_status_on_entering(
                LAST_STEP_LABEL,
                &work_item_due_on_sunday,
                december_noon(13)
            ),
            WorkItemDeadlineStatus::AtRisk
        );
    }

    /// Without a due date of its own, in an iteration ending on 8 December.
    fn work_item_of_iteration_ending_on_december_8() -> WorkItem {
        any_work_item()
            .without_due_date()
            .planned_in(iteration().ending_on(day_of_december(8)))
    }

    #[test]
    fn the_end_of_the_iteration_stands_in_for_a_missing_due_date() {
        assert_eq!(
            work_item_deadline(&work_item_of_iteration_ending_on_december_8()),
            Some(day_of_december(8))
        );
    }

    #[test]
    fn a_work_item_without_due_date_is_late_once_its_iteration_has_ended() {
        assert_eq!(
            deadline_status_on_entering(
                LAST_STEP_LABEL,
                &work_item_of_iteration_ending_on_december_8(),
                december(9)
            ),
            WorkItemDeadlineStatus::Late
        );
    }
}
