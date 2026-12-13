//! Whether an item will make its due date (or its iteration's end): late, at risk, on track, or no date.

use chrono::{DateTime, Days, NaiveDate, Utc};
use factory_domain::factory::Factory;
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::next_step::next_step;
use crate::step_at::StepAt;
use crate::working_days::{start_of_day, working_days_between};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ItemSchedule {
    /// The date is past.
    Late,
    /// Fewer working days remain than the expected working days still ahead.
    AtRisk,
    OnTrack,
    /// The item has no due date and no iteration end date.
    None,
}

/// The date the item must be done by: its due date, else its iteration's end date.
pub fn item_deadline(item: &WorkItem) -> Option<NaiveDate> {
    item.due_date.or_else(|| {
        item.iteration
            .as_ref()
            .and_then(|iteration| iteration.due_date)
    })
}

/// What is left of the current step's expected time, plus every later step along `feeds` until a line that `ends_at`.
pub fn expected_days_ahead(factory: &Factory, at: StepAt, days_in_step: f64) -> f64 {
    let mut ahead = (at.step_in(factory).expected_days - days_in_step).max(0.0);
    let mut current = at;
    // A validated configuration never loops; the bound only guards an unvalidated one.
    let bound = StepAt::all(factory).count();
    for _ in 0..bound {
        match next_step(factory, current) {
            Some(next) => {
                ahead += next.step_in(factory).expected_days;
                current = next;
            }
            None => break,
        }
    }
    ahead
}

/// A date is past once the day after it has started (UTC). A due date on a weekend leaves the working days up to it.
pub fn item_schedule(
    factory: &Factory,
    item: &WorkItem,
    at: StepAt,
    days_in_step: f64,
    now: DateTime<Utc>,
) -> ItemSchedule {
    let Some(date) = item_deadline(item) else {
        return ItemSchedule::None;
    };
    let end = start_of_day(date + Days::new(1));
    if now >= end {
        return ItemSchedule::Late;
    }
    if working_days_between(now, end) < expected_days_ahead(factory, at, days_in_step) {
        ItemSchedule::AtRisk
    } else {
        ItemSchedule::OnTrack
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{at, ends, factory, feeds, line, step, work_item};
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

    #[test]
    fn days_ahead_follow_feeds_to_the_end() {
        let f = chain();
        assert_eq!(
            expected_days_ahead(&f, StepAt { line: 0, step: 0 }, 0.5),
            1.5 + 3.0 + 4.0 + 1.0
        );
        assert_eq!(
            expected_days_ahead(&f, StepAt { line: 1, step: 1 }, 0.0),
            1.0
        );
    }

    #[test]
    fn overdue_step_leaves_nothing_of_itself() {
        let f = chain();
        assert_eq!(
            expected_days_ahead(&f, StepAt { line: 1, step: 0 }, 9.0),
            1.0
        );
    }

    #[test]
    fn no_date_is_none() {
        let mut item = work_item(1, &[]);
        item.due_date = None;
        assert_eq!(
            item_schedule(&chain(), &item, StepAt { line: 1, step: 1 }, 0.0, at(8, 0)),
            ItemSchedule::None
        );
    }

    #[test]
    fn past_date_is_late() {
        let mut item = work_item(1, &[]);
        item.due_date = Some(date(8));
        assert_eq!(
            item_schedule(&chain(), &item, StepAt { line: 1, step: 1 }, 0.0, at(9, 0)),
            ItemSchedule::Late
        );
    }

    #[test]
    fn due_today_with_enough_time_is_on_track() {
        let mut item = work_item(1, &[]);
        item.due_date = Some(date(8));
        // Tuesday 00:00, due that Tuesday: one day left and one day expected.
        assert_eq!(
            item_schedule(&chain(), &item, StepAt { line: 1, step: 1 }, 0.0, at(8, 0)),
            ItemSchedule::OnTrack
        );
    }

    #[test]
    fn too_little_time_left_is_at_risk() {
        let mut item = work_item(1, &[]);
        item.due_date = Some(date(10));
        // Monday noon: 3.5 working days left; 5 days expected ahead from dev::a.
        assert_eq!(
            item_schedule(&chain(), &item, StepAt { line: 1, step: 0 }, 0.0, at(7, 12)),
            ItemSchedule::AtRisk
        );
    }

    #[test]
    fn due_date_on_a_weekend_counts_up_to_friday() {
        let mut item = work_item(1, &[]);
        item.due_date = Some(date(13)); // Sunday
        let now = at(11, 0); // Friday 00:00: one working day left
        assert_eq!(
            item_schedule(&chain(), &item, StepAt { line: 1, step: 1 }, 0.0, now),
            ItemSchedule::OnTrack
        );
        assert_eq!(
            item_schedule(&chain(), &item, StepAt { line: 1, step: 0 }, 2.0, now),
            ItemSchedule::AtRisk
        );
        // On the Sunday itself no working time is left.
        assert_eq!(
            item_schedule(
                &chain(),
                &item,
                StepAt { line: 1, step: 1 },
                0.0,
                at(13, 12)
            ),
            ItemSchedule::AtRisk
        );
    }

    #[test]
    fn iteration_end_stands_in_for_a_missing_due_date() {
        let mut item = work_item(1, &[]);
        item.due_date = None;
        item.iteration = Some(Iteration {
            title: "Sprint".to_string(),
            start_date: None,
            due_date: Some(date(8)),
        });
        assert_eq!(item_deadline(&item), Some(date(8)));
        assert_eq!(
            item_schedule(&chain(), &item, StepAt { line: 1, step: 1 }, 0.0, at(9, 0)),
            ItemSchedule::Late
        );
    }
}
