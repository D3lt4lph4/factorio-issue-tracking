use chrono::{DateTime, Utc};

use crate::world::World;

impl World {
    pub fn close_issue(&mut self, issue_id: i64, closed_at: DateTime<Utc>) {
        self.issue_mut(issue_id).closed_at = Some(closed_at);
        self.touch_issue(issue_id, closed_at);
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;
    use crate::test_fixtures::{example_now, issue_created_at};

    #[test]
    fn a_closed_issue_keeps_the_instant_it_was_closed() {
        let mut world: World = World::new(1);
        let issue_id: i64 = issue_created_at(example_now()).add_to(&mut world);
        let closed_at: DateTime<Utc> = example_now() + Duration::hours(1);
        world.close_issue(issue_id, closed_at);
        assert!(world.issue(issue_id).is_closed());
        assert_eq!(world.issue(issue_id).closed_at, Some(closed_at));
    }

    #[test]
    fn closing_an_issue_updates_it() {
        let mut world: World = World::new(1);
        let issue_id: i64 = issue_created_at(example_now()).add_to(&mut world);
        let closed_at: DateTime<Utc> = example_now() + Duration::hours(1);
        world.close_issue(issue_id, closed_at);
        assert_eq!(world.issue(issue_id).updated_at, closed_at);
    }
}
