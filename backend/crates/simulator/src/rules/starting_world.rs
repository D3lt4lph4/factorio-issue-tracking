//! The world the simulator starts with: a floor at work for some weeks, its history dated back from now.

mod add_closed_issues;
mod add_features;
mod add_issues_spread_over_steps;
mod add_merge_requests;
mod add_second_step_labels;
mod add_started_issues;
mod add_stored_issues;
mod history_window;
mod journey;
mod remove_task_identifiers;
pub mod starting_size;

use chrono::{DateTime, Utc};

use crate::gitlab_layout::GitlabLayout;
use crate::rules::starting_world::history_window::HistoryWindow;
use crate::rules::starting_world::starting_size::StartingSize;
use crate::world::World;
use crate::world::days::days;

/// What the starting world depends on besides the configuration.
#[derive(Debug, Clone)]
pub struct WorldStart {
    pub starting_size: StartingSize,
    /// The same seed gives the same world.
    pub seed: u64,
    pub started_at: DateTime<Utc>,
}

/// The world while it is filled, with what every step of the filling reads.
struct WorldBeingFilled<'a> {
    world: World,
    gitlab_layout: &'a GitlabLayout,
    history_window: HistoryWindow,
}

/// Fills the lines one after the other, then adds what depends on all the issues. The order of these steps decides what
/// a seed gives.
pub fn starting_world(gitlab_layout: &GitlabLayout, world_start: &WorldStart) -> World {
    let WorldStart {
        starting_size,
        seed,
        started_at,
    }: &WorldStart = world_start;
    let mut world_being_filled: WorldBeingFilled<'_> = WorldBeingFilled {
        world: World::new(*seed),
        gitlab_layout,
        history_window: HistoryWindow {
            starts_at: *started_at - days(f64::from(starting_size.history_days)),
            ends_at: *started_at,
        },
    };
    world_being_filled.add_features(starting_size.feature_count);
    for line_index in 0..gitlab_layout.simulated_lines.len() {
        world_being_filled.add_open_issues(line_index, starting_size);
        world_being_filled
            .add_finished_issues(line_index, starting_size.closed_issue_count_per_line);
        world_being_filled.add_issues_gone_by_exits(line_index);
    }
    world_being_filled.add_merge_requests();
    world_being_filled.remove_some_task_identifiers();
    world_being_filled.add_some_second_step_labels();
    world_being_filled.world
}

impl WorldBeingFilled<'_> {
    fn add_open_issues(&mut self, line_index: usize, starting_size: &StartingSize) {
        let has_storage: bool = self.gitlab_layout.line_at(line_index).storage.is_some();
        let feeds_a_line: bool = self.gitlab_layout.simulated_lines[line_index]
            .fed_line_index
            .is_some();
        match (has_storage, feeds_a_line) {
            (true, true) => {
                let issue_count_before: usize = self.world.issues.len();
                self.add_started_issues(line_index);
                let started_issue_count: u32 =
                    (self.world.issues.len() - issue_count_before) as u32;
                let stored_issue_count: u32 = starting_size
                    .open_issue_count_per_feeding_line
                    .saturating_sub(started_issue_count);
                self.add_stored_issues(line_index, stored_issue_count);
            }
            (true, false) => {
                self.add_stored_issues(line_index, starting_size.stored_issue_count);
                self.add_started_issues(line_index);
            }
            (false, true) => self.add_issues_spread_over_steps(
                line_index,
                starting_size.open_issue_count_per_feeding_line,
            ),
            (false, false) => self.add_started_issues(line_index),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::world::issue::Issue;
    use crate::world::label_change::LabelChange;
    use chrono::Duration;

    use super::*;
    use crate::test_fixtures::{
        BUGS_LINE_INDEX, DEVELOPMENT_LINE_INDEX, EXAMPLE_SEED, FUNCTIONAL_LINE_INDEX, HISTORY_DAYS,
        OPEN_ISSUE_COUNT_PER_FEEDING_LINE, OTHER_SEED, STORED_ISSUE_COUNT, TECHNICAL_LINE_INDEX,
        example_layout, example_layout_with_functional_storage, example_now, example_world,
        example_world_start,
    };

    fn open_issue_count_of_line(
        gitlab_layout: &GitlabLayout,
        world: &World,
        line_index: usize,
    ) -> usize {
        world
            .issues
            .iter()
            .filter(|issue: &&Issue| {
                !issue.is_closed()
                    && issue.project_path == gitlab_layout.simulated_lines[line_index].project_path
            })
            .count()
    }

    #[test]
    fn the_storage_of_a_line_that_ends_holds_as_many_issues_as_the_starting_size_says() {
        let gitlab_layout: GitlabLayout = example_layout();
        let stored_issue_ids: Vec<i64> = example_world(&gitlab_layout)
            .open_issue_ids_in_storage(&gitlab_layout, DEVELOPMENT_LINE_INDEX);
        assert_eq!(stored_issue_ids.len(), STORED_ISSUE_COUNT);
    }

    #[test]
    fn each_feeding_line_has_as_many_open_issues_as_the_starting_size_says() {
        let gitlab_layout: GitlabLayout = example_layout();
        let world: World = example_world(&gitlab_layout);
        for line_index in [FUNCTIONAL_LINE_INDEX, BUGS_LINE_INDEX, TECHNICAL_LINE_INDEX] {
            assert_eq!(
                open_issue_count_of_line(&gitlab_layout, &world, line_index),
                OPEN_ISSUE_COUNT_PER_FEEDING_LINE,
                "line {line_index}"
            );
        }
    }

    #[test]
    fn a_feeding_line_with_a_storage_has_as_many_open_issues_as_the_starting_size_says() {
        let gitlab_layout: GitlabLayout = example_layout_with_functional_storage();
        let world: World = example_world(&gitlab_layout);
        assert_eq!(
            open_issue_count_of_line(&gitlab_layout, &world, FUNCTIONAL_LINE_INDEX),
            OPEN_ISSUE_COUNT_PER_FEEDING_LINE
        );
    }

    #[test]
    fn a_feeding_line_stores_the_open_issues_that_are_not_started() {
        let gitlab_layout: GitlabLayout = example_layout_with_functional_storage();
        let world: World = example_world(&gitlab_layout);
        let stored_issue_count: usize = world
            .open_issue_ids_in_storage(&gitlab_layout, FUNCTIONAL_LINE_INDEX)
            .len();
        let place_count_of_drafting: usize = 2;
        let place_count_of_validation: usize = 2;
        let issue_count_queued_before_validation: usize = 3;
        let started_issue_count: usize = place_count_of_drafting
            + place_count_of_validation
            + issue_count_queued_before_validation;
        assert_eq!(
            stored_issue_count,
            OPEN_ISSUE_COUNT_PER_FEEDING_LINE - started_issue_count
        );
    }

    fn history_starts_at() -> DateTime<Utc> {
        example_now() - Duration::days(HISTORY_DAYS)
    }

    #[test]
    fn no_label_change_is_older_than_the_history() {
        assert!(
            example_world(&example_layout())
                .label_changes
                .iter()
                .all(|label_change: &LabelChange| label_change.changed_at >= history_starts_at())
        );
    }

    #[test]
    fn some_label_changes_are_from_the_first_quarter_of_the_history() {
        let first_quarter_ends_at: DateTime<Utc> =
            history_starts_at() + Duration::days(HISTORY_DAYS / 4);
        assert!(
            example_world(&example_layout())
                .label_changes
                .iter()
                .any(|label_change: &LabelChange| label_change.changed_at < first_quarter_ends_at)
        );
    }

    #[test]
    fn everything_happened_before_the_start() {
        assert!(
            example_world(&example_layout())
                .issues
                .iter()
                .all(|issue: &Issue| issue.updated_at < example_now())
        );
    }

    fn world_from_seed(seed: u64) -> World {
        let world_start: WorldStart = WorldStart {
            seed,
            ..example_world_start()
        };
        starting_world(&example_layout(), &world_start)
    }

    #[test]
    fn the_same_seed_gives_the_same_world() {
        let world: World = world_from_seed(EXAMPLE_SEED);
        let other_world: World = world_from_seed(EXAMPLE_SEED);
        assert_eq!(world.issues, other_world.issues);
        assert_eq!(world.merge_requests, other_world.merge_requests);
    }

    #[test]
    fn another_seed_gives_another_world() {
        assert_ne!(
            world_from_seed(EXAMPLE_SEED).issues,
            world_from_seed(OTHER_SEED).issues
        );
    }
}
