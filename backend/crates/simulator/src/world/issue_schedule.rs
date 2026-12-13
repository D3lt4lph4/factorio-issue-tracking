use chrono::{DateTime, Days, NaiveDate, Utc};

use crate::world::world_state::World;

/// The first day of sprint 0; a sprint lasts two weeks.
fn first_sprint_start() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 1, 5).expect("a valid date")
}

/// The first and last day of sprint `number`.
pub fn sprint_dates(number: i64) -> (NaiveDate, NaiveDate) {
    let start = first_sprint_start() + chrono::Duration::days(14 * number);
    (start, start + chrono::Duration::days(13))
}

impl World {
    /// Gives an issue created at `created_at` a due date (about two in three), or a sprint (about one in six), or neither.
    pub fn schedule_issue(&mut self, issue_id: i64, created_at: DateTime<Utc>) {
        let roll = self.random.below(100);
        let created_on = created_at.date_naive();
        if roll < 66 {
            let due = created_on + Days::new(self.random.between(7, 50) as u64);
            self.issue_mut(issue_id).due_date = Some(due);
        } else if roll < 82 {
            let current = (created_on - first_sprint_start())
                .num_days()
                .div_euclid(14);
            self.issue_mut(issue_id).sprint = Some(current + self.random.between(0, 2));
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn sprints_last_two_weeks_and_follow_each_other() {
        let (start, end) = sprint_dates(0);
        assert_eq!(start.to_string(), "2026-01-05");
        assert_eq!(end.to_string(), "2026-01-18");
        assert_eq!(sprint_dates(1).0.to_string(), "2026-01-19");
    }

    #[test]
    fn about_three_issues_in_four_get_a_date_or_a_sprint() {
        let mut world = World::new(4);
        let at = Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0).unwrap();
        for _ in 0..200 {
            let id = world.create_issue("g/p", "t".into(), vec![], at);
            world.schedule_issue(id, at);
        }
        let dated = world.issues.iter().filter(|i| i.due_date.is_some()).count();
        let sprints = world.issues.iter().filter(|i| i.sprint.is_some()).count();
        assert!((100..160).contains(&dated), "{dated}");
        assert!((15..55).contains(&sprints), "{sprints}");
        assert!(
            world
                .issues
                .iter()
                .all(|i| i.due_date.is_none() || i.sprint.is_none())
        );
    }
}
