use chrono::{DateTime, Utc};
use factory_domain::computed::floor_plan::step_plan::StepPlan;
use factory_domain::computed::floor_plan::storage_plan::StoragePlan;

use crate::gitlab_layout::GitlabLayout;
use crate::gitlab_layout::step_address::StepAddress;
use crate::rules::storage_priority::priority_number_of;
use crate::world::World;
use crate::world::random_username::random_username;

/// Free places on the first step of a line with a storage are filled from it. The issue leaves the storage and starts
/// the step.
pub fn pull_from_storages(world: &mut World, gitlab_layout: &GitlabLayout, now: DateTime<Utc>) {
    for (line_index, line) in gitlab_layout.lines().enumerate() {
        let Some(storage): &Option<StoragePlan> = &line.storage else {
            continue;
        };
        let first_step: &StepPlan = &line.steps[0];
        let first_step_address: StepAddress = StepAddress {
            line_index,
            step_index: 0,
        };
        let issue_count_at_first_step: usize = world
            .open_issue_ids_at_step(gitlab_layout, first_step_address)
            .len();
        let free_place_count: usize =
            (first_step.place_count as usize).saturating_sub(issue_count_at_first_step);
        let mut stored_issue_ids: Vec<i64> =
            world.open_issue_ids_in_storage(gitlab_layout, line_index);
        stored_issue_ids.sort_by_key(|&issue_id: &i64| PullRank::of(world, storage, issue_id));
        for issue_id in stored_issue_ids.into_iter().take(free_place_count) {
            world.remove_label(issue_id, &storage.label, now);
            world.add_label(issue_id, &first_step.label, now);
            world.issue_mut(issue_id).assignees = vec![random_username(&mut world.random)];
        }
    }
}

/// Which stored issue is pulled first, compared field by field: those with a priority, the lowest number first, then the
/// longest stored.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct PullRank {
    lacks_priority: bool,
    priority_number: Option<u32>,
    stored_at: DateTime<Utc>,
    issue_id: i64,
}

impl PullRank {
    fn of(world: &World, storage: &StoragePlan, issue_id: i64) -> Self {
        let priority_number: Option<u32> =
            priority_number_of(world.issue(issue_id), &storage.priority_prefix);
        Self {
            lacks_priority: priority_number.is_none(),
            priority_number,
            stored_at: world.label_added_at(issue_id, &storage.label),
            issue_id,
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;
    use crate::test_fixtures::{
        DOING_ADDRESS, empty_world, example_issue, example_layout, example_now, issue_created_at,
    };
    use factory_domain::label::Label;

    /// How many issues the first step of the development line, Doing, has room for.
    const PLACE_COUNT_OF_DOING: usize = 4;

    /// The development line with some of the places of its first step taken, and what its storage holds.
    struct DevelopmentLine {
        world: World,
    }

    impl DevelopmentLine {
        fn with_one_free_place() -> Self {
            Self::with_taken_places(PLACE_COUNT_OF_DOING - 1)
        }

        fn with_no_free_place() -> Self {
            Self::with_taken_places(PLACE_COUNT_OF_DOING)
        }

        fn with_taken_places(taken_place_count: usize) -> Self {
            let mut world: World = empty_world();
            for _ in 0..taken_place_count {
                example_issue()
                    .labelled(&["cat::dev", "dev::doing"])
                    .add_to(&mut world);
            }
            Self { world }
        }

        /// Stores an issue without a priority and returns its id.
        fn store_issue(&mut self) -> i64 {
            self.store_hours_ago(1, &[])
        }

        fn store_hours_ago(&mut self, hours_stored: i64, priority_labels: &[&str]) -> i64 {
            issue_created_at(example_now() - Duration::hours(hours_stored))
                .labelled(&["cat::dev", "dev::backlog"])
                .labelled(priority_labels)
                .add_to(&mut self.world)
        }

        fn pull(&mut self) {
            let pulled_at: DateTime<Utc> = example_now() + Duration::hours(1);
            pull_from_storages(&mut self.world, &example_layout(), pulled_at);
        }

        fn is_started(&self, issue_id: i64) -> bool {
            self.world
                .open_issue_ids_at_step(&example_layout(), DOING_ADDRESS)
                .contains(&issue_id)
        }
    }

    #[test]
    fn the_lowest_priority_number_is_pulled_before_an_issue_stored_longer() {
        let mut development_line: DevelopmentLine = DevelopmentLine::with_one_free_place();
        let later_issue_id: i64 = development_line.store_hours_ago(50, &["priority::4"]);
        let first_issue_id: i64 = development_line.store_hours_ago(10, &["priority::1"]);
        development_line.pull();
        assert!(development_line.is_started(first_issue_id));
        assert!(!development_line.is_started(later_issue_id));
    }

    #[test]
    fn an_issue_without_a_priority_is_pulled_last_even_when_stored_longest() {
        let mut development_line: DevelopmentLine = DevelopmentLine::with_one_free_place();
        let issue_id_without_priority: i64 = development_line.store_hours_ago(100, &[]);
        let issue_id_with_priority: i64 = development_line.store_hours_ago(50, &["priority::4"]);
        development_line.pull();
        assert!(development_line.is_started(issue_id_with_priority));
        assert!(!development_line.is_started(issue_id_without_priority));
    }

    #[test]
    fn among_equal_priorities_the_longest_stored_is_pulled_first() {
        let mut development_line: DevelopmentLine = DevelopmentLine::with_one_free_place();
        let newest_issue_id: i64 = development_line.store_hours_ago(10, &["priority::1"]);
        let oldest_issue_id: i64 = development_line.store_hours_ago(20, &["priority::1"]);
        development_line.pull();
        assert!(development_line.is_started(oldest_issue_id));
        assert!(!development_line.is_started(newest_issue_id));
    }

    #[test]
    fn nothing_is_pulled_when_no_place_is_free() {
        let mut development_line: DevelopmentLine = DevelopmentLine::with_no_free_place();
        let issue_id: i64 = development_line.store_issue();
        development_line.pull();
        assert!(!development_line.is_started(issue_id));
    }

    #[test]
    fn a_pulled_issue_swaps_the_storage_label_for_the_step_label() {
        let mut development_line: DevelopmentLine = DevelopmentLine::with_one_free_place();
        let issue_id: i64 = development_line.store_issue();
        development_line.pull();
        assert_eq!(
            development_line.world.issue(issue_id).labels,
            [Label::from("cat::dev"), Label::from("dev::doing")]
        );
    }

    #[test]
    fn a_pulled_issue_keeps_its_priority_label() {
        let mut development_line: DevelopmentLine = DevelopmentLine::with_one_free_place();
        let issue_id: i64 = development_line.store_hours_ago(10, &["priority::1"]);
        development_line.pull();
        assert!(development_line.is_started(issue_id));
        assert!(
            development_line
                .world
                .issue(issue_id)
                .has_label(&Label::from("priority::1"))
        );
    }

    #[test]
    fn a_pulled_issue_is_assigned_to_one_person() {
        let mut development_line: DevelopmentLine = DevelopmentLine::with_one_free_place();
        let issue_id: i64 = development_line.store_issue();
        development_line.pull();
        assert_eq!(development_line.world.issue(issue_id).assignees.len(), 1);
    }
}
