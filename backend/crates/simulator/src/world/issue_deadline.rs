use chrono::NaiveDate;
use std::ops::RangeInclusive;

use chrono::{DateTime, Duration, Utc};

use crate::world::World;
use crate::world::iteration_dates::iteration_number_on;

const DUE_DATE_CHANCE_PERCENT: usize = 66;
const ITERATION_CHANCE_PERCENT: usize = 16;

const DAY_COUNT_FROM_CREATION_TO_DUE_DATE: RangeInclusive<i64> = 7..=50;
/// How many iterations after the one an issue is created in it is planned.
const ITERATION_COUNT_AHEAD: RangeInclusive<i64> = 0..=2;

impl World {
    /// Gives an issue a due date, or an iteration, or neither.
    pub fn give_issue_deadline(&mut self, issue_id: i64, created_at: DateTime<Utc>) {
        let percent_drawn: usize = self.random.percent_drawn();
        let created_on: NaiveDate = created_at.date_naive();
        if percent_drawn < DUE_DATE_CHANCE_PERCENT {
            let day_count: i64 = self
                .random
                .whole_number_in(DAY_COUNT_FROM_CREATION_TO_DUE_DATE);
            self.issue_mut(issue_id).due_date = Some(created_on + Duration::days(day_count));
        } else if percent_drawn < DUE_DATE_CHANCE_PERCENT + ITERATION_CHANCE_PERCENT {
            let iteration_count_ahead: i64 = self.random.whole_number_in(ITERATION_COUNT_AHEAD);
            self.issue_mut(issue_id).iteration_number =
                Some(iteration_number_on(created_on) + iteration_count_ahead);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::world::issue::Issue;
    use std::ops::Range;

    use super::*;
    use crate::test_fixtures::{empty_world, example_issue, example_now};

    const ISSUE_COUNT: usize = 200;

    fn world_of_issues_given_deadlines() -> World {
        let mut world: World = empty_world();
        for _ in 0..ISSUE_COUNT {
            let issue_id: i64 = example_issue().add_to(&mut world);
            world.give_issue_deadline(issue_id, example_now());
        }
        world
    }

    #[test]
    fn about_two_issues_in_three_get_a_due_date() {
        let world: World = world_of_issues_given_deadlines();
        let dated_issue_count: usize = world
            .issues
            .iter()
            .filter(|issue: &&Issue| issue.due_date.is_some())
            .count();
        let about_two_in_three_issue_counts: Range<usize> = 100..160;
        assert!(
            about_two_in_three_issue_counts.contains(&dated_issue_count),
            "{dated_issue_count}"
        );
    }

    #[test]
    fn about_one_issue_in_six_gets_an_iteration() {
        let world: World = world_of_issues_given_deadlines();
        let planned_issue_count: usize = world
            .issues
            .iter()
            .filter(|issue: &&Issue| issue.iteration_number.is_some())
            .count();
        let about_one_in_six_issue_counts: Range<usize> = 15..55;
        assert!(
            about_one_in_six_issue_counts.contains(&planned_issue_count),
            "{planned_issue_count}"
        );
    }

    #[test]
    fn no_issue_has_both_a_due_date_and_an_iteration() {
        let world: World = world_of_issues_given_deadlines();
        assert!(
            world
                .issues
                .iter()
                .all(|issue: &Issue| issue.due_date.is_none() || issue.iteration_number.is_none())
        );
    }
}
