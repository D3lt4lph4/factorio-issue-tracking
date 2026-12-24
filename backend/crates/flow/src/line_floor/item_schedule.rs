//! Whether an item will make its due date (or its iteration's end): late, at risk, on track, or no date.

use chrono::{Days, NaiveDate};
use factory_domain::factory::Factory;
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::line_floor::work_item_at_step::WorkItemAtStep;
use crate::next_step::next_step;
use crate::positioned_factory::PositionedFactory;
use crate::step_address::StepAddress;
use crate::working_days::{start_of_day, working_days_between};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ItemSchedule {
    /// The date is past.
    Late,
    /// Fewer working days remain than the expected working days still expected_days_ahead.
    AtRisk,
    OnTrack,
    /// The item has no due date and no iteration end date.
    None,
}

/// The date the item must be done by: its due date, else its iteration's end date.
pub fn item_deadline(work_item: &WorkItem) -> Option<NaiveDate> {
    work_item.due_date.or_else(|| {
        work_item
            .iteration
            .as_ref()
            .and_then(|iteration| iteration.due_date)
    })
}

/// What is left of the current step's expected time, plus every later step along `feeds` until a line that `ends_at`.
pub fn expected_days_ahead(factory: &Factory, step_address: StepAddress, days_in_step: f64) -> f64 {
    let mut expected_days_ahead =
        (step_address.step_in(factory).expected_days - days_in_step).max(0.0);
    let mut current_step_address = step_address;
    // A validated configuration never loops; the bound only guards an unvalidated one.
    let step_count = StepAddress::all(factory).count();
    for _ in 0..step_count {
        match next_step(factory, current_step_address) {
            Some(next_step_address) => {
                expected_days_ahead += next_step_address.step_in(factory).expected_days;
                current_step_address = next_step_address;
            }
            None => break,
        }
    }
    expected_days_ahead
}

/// A date is past once the day after it has started (UTC). A due date on a weekend leaves the working days up to it.
pub fn item_schedule(
    positioned_factory: &PositionedFactory,
    work_item_at_step: &WorkItemAtStep,
) -> ItemSchedule {
    let Some(deadline) = item_deadline(work_item_at_step.work_item_with_history.work_item) else {
        return ItemSchedule::None;
    };
    let now = positioned_factory.snapshot_period.now;
    let end_of_deadline = start_of_day(deadline + Days::new(1));
    if now >= end_of_deadline {
        return ItemSchedule::Late;
    }
    let expected_days_ahead = expected_days_ahead(
        positioned_factory.factory,
        work_item_at_step.step_address,
        work_item_at_step.days_in_step(now),
    );
    if working_days_between(now, end_of_deadline) < expected_days_ahead {
        ItemSchedule::AtRisk
    } else {
        ItemSchedule::OnTrack
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        december, december_noon, ends, everything_until, factory, feeds, line, step,
        without_history, work_item,
    };
    use chrono::{DateTime, Utc};
    use factory_domain::iteration::Iteration;

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    /// spec (2 + 3 days) feeds dev (4 + 1 days), which ends.
    fn chain() -> Factory {
        factory(vec![
            line(
                "spec",
                vec![step("spec::a", 1, 2.0), step("spec::b", 1, 3.0)],
                feeds("dev"),
            ),
            line(
                "dev",
                vec![step("dev::a", 1, 4.0), step("dev::b", 1, 1.0)],
                ends(),
            ),
            line("other", vec![step("other::a", 1, 50.0)], ends()),
        ])
    }

    /// The schedule of a work item at that step of `chain` since `entered_at`.
    fn schedule_of(
        work_item: &WorkItem,
        step_address: StepAddress,
        entered_at: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> ItemSchedule {
        item_schedule(
            &PositionedFactory::new(&chain(), vec![], &everything_until(now)),
            &WorkItemAtStep {
                work_item_with_history: &without_history(work_item),
                step_address,
                entered_at,
                several_steps: false,
            },
        )
    }

    #[test]
    fn days_ahead_follow_feeds_to_the_end() {
        let factory = chain();
        assert_eq!(
            expected_days_ahead(
                &factory,
                StepAddress {
                    line_index: 0,
                    step_index: 0
                },
                0.5
            ),
            1.5 + 3.0 + 4.0 + 1.0
        );
        assert_eq!(
            expected_days_ahead(
                &factory,
                StepAddress {
                    line_index: 1,
                    step_index: 1
                },
                0.0
            ),
            1.0
        );
    }

    #[test]
    fn overdue_step_leaves_nothing_of_itself() {
        let factory = chain();
        assert_eq!(
            expected_days_ahead(
                &factory,
                StepAddress {
                    line_index: 1,
                    step_index: 0
                },
                9.0
            ),
            1.0
        );
    }

    #[test]
    fn no_date_is_none() {
        let mut work_item = work_item(1, &[]);
        work_item.due_date = None;
        assert_eq!(
            schedule_of(
                &work_item,
                StepAddress {
                    line_index: 1,
                    step_index: 1
                },
                december(8),
                december(8)
            ),
            ItemSchedule::None
        );
    }

    #[test]
    fn past_date_is_late() {
        let mut work_item = work_item(1, &[]);
        work_item.due_date = Some(date(8));
        assert_eq!(
            schedule_of(
                &work_item,
                StepAddress {
                    line_index: 1,
                    step_index: 1
                },
                december(9),
                december(9)
            ),
            ItemSchedule::Late
        );
    }

    #[test]
    fn due_today_with_enough_time_is_on_track() {
        let mut work_item = work_item(1, &[]);
        work_item.due_date = Some(date(8));
        // Tuesday 00:00, due that Tuesday: one day left and one day expected.
        assert_eq!(
            schedule_of(
                &work_item,
                StepAddress {
                    line_index: 1,
                    step_index: 1
                },
                december(8),
                december(8)
            ),
            ItemSchedule::OnTrack
        );
    }

    #[test]
    fn too_little_time_left_is_at_risk() {
        let mut work_item = work_item(1, &[]);
        work_item.due_date = Some(date(10));
        // Monday noon: 3.5 working days left; 5 days expected ahead from dev::a.
        assert_eq!(
            schedule_of(
                &work_item,
                StepAddress {
                    line_index: 1,
                    step_index: 0
                },
                december_noon(7),
                december_noon(7)
            ),
            ItemSchedule::AtRisk
        );
    }

    #[test]
    fn due_date_on_a_weekend_counts_up_to_friday() {
        let mut work_item = work_item(1, &[]);
        work_item.due_date = Some(date(13)); // Sunday
        let now = december(11); // Friday 00:00: one working day left
        assert_eq!(
            schedule_of(
                &work_item,
                StepAddress {
                    line_index: 1,
                    step_index: 1
                },
                now,
                now
            ),
            ItemSchedule::OnTrack
        );
        assert_eq!(
            schedule_of(
                &work_item,
                StepAddress {
                    line_index: 1,
                    step_index: 0
                },
                december(9),
                now
            ),
            ItemSchedule::AtRisk
        );
        // On the Sunday itself no working time is left.
        assert_eq!(
            schedule_of(
                &work_item,
                StepAddress {
                    line_index: 1,
                    step_index: 1
                },
                december_noon(13),
                december_noon(13)
            ),
            ItemSchedule::AtRisk
        );
    }

    #[test]
    fn iteration_end_stands_in_for_a_missing_due_date() {
        let mut work_item = work_item(1, &[]);
        work_item.due_date = None;
        work_item.iteration = Some(Iteration {
            title: "Sprint".to_string(),
            start_date: None,
            due_date: Some(date(8)),
        });
        assert_eq!(item_deadline(&work_item), Some(date(8)));
        assert_eq!(
            schedule_of(
                &work_item,
                StepAddress {
                    line_index: 1,
                    step_index: 1
                },
                december(9),
                december(9)
            ),
            ItemSchedule::Late
        );
    }
}
