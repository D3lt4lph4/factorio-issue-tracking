use chrono::{DateTime, Utc};

use crate::rules::seed_closed_items::seed_closed_items;
use crate::rules::seed_merge_requests::seed_merge_requests;
use crate::rules::seed_oddities::seed_oddities;
use crate::rules::seed_spread_items::seed_spread_items;
use crate::rules::seed_started_items::seed_started_items;
use crate::rules::seed_stored_items::seed_stored_items;
use crate::world::duration_in_days::days;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::world_state::World;

/// How much the starting world holds.
#[derive(Debug, Clone, PartialEq)]
pub struct StartingSize {
    /// Open items of each line that feeds another line: on its steps and, when it has a storage, the rest stored;
    /// without a storage, spread over the steps.
    pub open_items_per_feeding_line: u32,
    /// Items waiting in the storage of each line that has one and feeds no other line.
    pub stored_items: u32,
    /// Closed items of the past per line (finished or released), plus a few per exit.
    pub closed_items_per_line: u32,
    pub features: u32,
    /// How far back label changes may be dated.
    pub history_days: u32,
}

impl Default for StartingSize {
    fn default() -> Self {
        Self {
            open_items_per_feeding_line: 20,
            stored_items: 300,
            closed_items_per_line: 25,
            features: 6,
            history_days: 60,
        }
    }
}

/// The world at start: features, then for each line its open items (stored, on the steps, or spread over them), its closed
/// items of the past, then merge requests and the planted oddities. Label changes are dated back from `now`.
pub fn starting_world(
    setup: &SimulatedSetup,
    size: &StartingSize,
    seed: u64,
    now: DateTime<Utc>,
) -> World {
    let mut world = World::new(seed);
    let floor = now - days(f64::from(size.history_days));
    world.add_features(size.features as usize);
    for line in 0..setup.factory.lines.len() {
        let line_config = &setup.factory.lines[line];
        if line_config.storage.is_some() && setup.fed_line(line).is_some() {
            let before = world.issues.len();
            seed_started_items(&mut world, setup, line, now, floor);
            let started = (world.issues.len() - before) as u32;
            let stored = size.open_items_per_feeding_line.saturating_sub(started);
            seed_stored_items(&mut world, setup, line, stored, now, floor);
        } else if line_config.storage.is_some() {
            seed_stored_items(&mut world, setup, line, size.stored_items, now, floor);
            seed_started_items(&mut world, setup, line, now, floor);
        } else if setup.fed_line(line).is_some() {
            seed_spread_items(
                &mut world,
                setup,
                line,
                size.open_items_per_feeding_line,
                now,
                floor,
            );
        } else {
            seed_started_items(&mut world, setup, line, now, floor);
        }
        seed_closed_items(
            &mut world,
            setup,
            line,
            size.closed_items_per_line,
            now,
            floor,
        );
    }
    seed_merge_requests(&mut world, setup);
    seed_oddities(&mut world, setup, now);
    world
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        DEVELOPMENT, example_now, example_setup, example_setup_with_label_prefix_features,
    };
    use crate::world::issue_position::{IssuePosition, position_of};

    #[test]
    fn counts_follow_the_size_and_the_configuration() {
        let setup = example_setup();
        let world = starting_world(&setup, &StartingSize::default(), 1, example_now());
        assert_eq!(
            world.open_issue_ids_in_storage(&setup, DEVELOPMENT).len(),
            300
        );
        for line in [0, 1, 2] {
            let open = world
                .issues
                .iter()
                .filter(|issue| !issue.closed && issue.project_path == setup.line_projects[line])
                .count();
            assert_eq!(open, 20, "line {line}");
        }
        let steps = &setup.factory.lines[DEVELOPMENT].steps;
        for (index, step) in steps.iter().enumerate() {
            let count = world
                .open_issue_ids_at_step(&setup, DEVELOPMENT, index)
                .len();
            assert!(
                count as u32 >= step.places.saturating_sub(1),
                "{}",
                step.label
            );
        }
        assert!(world.open_issue_ids_at_step(&setup, DEVELOPMENT, 1).len() > 2);
        assert!(world.issues.iter().any(|issue| issue.closed));
        assert!(
            world
                .issues
                .iter()
                .any(|issue| matches!(position_of(&setup, issue), IssuePosition::Exit { .. }))
        );
    }

    #[test]
    fn history_is_backdated_within_the_window_and_before_now() {
        let setup = example_setup();
        let now = example_now();
        let world = starting_world(&setup, &StartingSize::default(), 1, now);
        let floor = now - days(60.0);
        assert!(
            world
                .label_changes
                .iter()
                .all(|change| change.at >= floor && change.at < now)
        );
        assert!(world.issues.iter().all(|issue| issue.updated_at < now));
        assert!(
            world
                .label_changes
                .iter()
                .any(|change| change.at < now - days(45.0))
        );
    }

    #[test]
    fn the_same_seed_gives_the_same_world() {
        let setup = example_setup();
        let first = starting_world(&setup, &StartingSize::default(), 9, example_now());
        let second = starting_world(&setup, &StartingSize::default(), 9, example_now());
        assert_eq!(first.issues, second.issues);
        assert_eq!(first.merge_requests, second.merge_requests);
        let other = starting_world(&setup, &StartingSize::default(), 10, example_now());
        assert_ne!(first.issues, other.issues);
    }

    #[test]
    fn review_items_have_merge_requests_some_without_reviewer_and_some_without_any() {
        let setup = example_setup();
        let world = starting_world(&setup, &StartingSize::default(), 1, example_now());
        assert!(!world.merge_requests.is_empty());
        assert!(
            world
                .merge_requests
                .iter()
                .any(|mr| mr.reviewers.is_empty() && !mr.merged)
        );
        assert!(world.merge_requests.iter().any(|mr| mr.merged));
        let at_review = world.open_issue_ids_at_step(&setup, DEVELOPMENT, 1);
        assert!(
            at_review
                .iter()
                .any(|id| world.merge_requests.iter().any(|mr| mr.issue_id == *id))
        );
    }

    #[test]
    fn oddities_are_planted() {
        let setup = example_setup();
        let world = starting_world(&setup, &StartingSize::default(), 1, example_now());
        let without_identifier = world
            .issues
            .iter()
            .filter(|issue| !issue.title.starts_with("TASK-"))
            .count();
        assert!(without_identifier >= 1);
        let two_steps = world
            .issues
            .iter()
            .filter(|issue| {
                !issue.closed
                    && setup
                        .factory
                        .lines
                        .iter()
                        .flat_map(|line| &line.steps)
                        .filter(|step| issue.labels.contains(&step.label))
                        .count()
                        > 1
            })
            .count();
        assert!(two_steps >= 1);
    }

    #[test]
    fn with_label_prefix_features_the_labels_carry_them() {
        let setup = example_setup_with_label_prefix_features();
        let world = starting_world(&setup, &StartingSize::default(), 1, example_now());
        assert!(
            world
                .issues
                .iter()
                .any(|issue| issue.labels.iter().any(|l| l.starts_with("feature::")))
        );
        let with_feature = world
            .issues
            .iter()
            .find(|issue| issue.feature.is_some())
            .unwrap();
        let title = &world.features[with_feature.feature.unwrap()].title;
        assert!(with_feature.labels.contains(&format!("feature::{title}")));
    }
}
