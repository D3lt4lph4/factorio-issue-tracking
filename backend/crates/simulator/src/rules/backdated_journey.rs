use chrono::{DateTime, Duration, Utc};

use crate::rules::storage_priority::random_priority;
use crate::world::duration_in_days::days;
use crate::world::issue_title::new_title;
use crate::world::simulated_setup::SimulatedSetup;
use crate::world::simulated_users::SIMULATED_USERS;
use crate::world::world_state::World;

/// An item that has walked through the storage and the steps of a line up to a given point, with its label changes dated in the past.
pub struct Journey {
    pub line_index: usize,
    /// The last step it entered; `None` when it is still in the storage (the line must have one).
    pub through_step: Option<usize>,
    /// When it entered the storage (without a step) or the last step.
    pub entered_last_at: DateTime<Utc>,
    pub feature: Option<usize>,
    pub assigned: bool,
}

/// Creates the issue of a journey and returns its id. Earlier stops are dated backwards from `entered_last_at`
/// by plausible stays, none earlier than `history_floor`; each stop is entered by removing the previous label and adding its own.
pub fn create_item_with_journey(
    world: &mut World,
    setup: &SimulatedSetup,
    journey: &Journey,
    history_floor: DateTime<Utc>,
) -> i64 {
    let line = &setup.factory.lines[journey.line_index];
    let mut stops: Vec<(String, f64)> = Vec::new();
    if let Some(storage) = &line.storage {
        stops.push((
            storage.label.clone(),
            world.random.between_fractions(2.0, 25.0),
        ));
    }
    if let Some(last) = journey.through_step {
        for step in &line.steps[..=last] {
            let stay = step.expected_days * world.random.between_fractions(0.5, 1.6);
            stops.push((step.label.clone(), stay));
        }
    }
    assert!(!stops.is_empty(), "a journey needs a storage or a step");

    let mut entries = vec![journey.entered_last_at; stops.len()];
    for index in (0..stops.len() - 1).rev() {
        entries[index] = entries[index + 1] - days(stops[index].1);
    }
    for (index, entry) in entries.iter_mut().enumerate() {
        *entry = (*entry).max(history_floor + Duration::seconds(3 * index as i64));
    }

    let title = new_title(world, setup);
    let assignees = if journey.assigned && journey.through_step.is_some() {
        vec![world.random.pick(&SIMULATED_USERS).to_string()]
    } else {
        Vec::new()
    };
    let id = world.create_issue(
        &setup.line_projects[journey.line_index],
        title,
        assignees,
        entries[0],
    );
    world.schedule_issue(id, entries[0]);
    if let Some(feature) = journey.feature {
        world.assign_feature(setup, id, feature, entries[0]);
    }
    for (index, (label, _)) in stops.iter().enumerate() {
        if index > 0 {
            world.remove_label(id, &stops[index - 1].0, entries[index]);
        }
        let entered = entries[index] + Duration::seconds(1);
        world.add_label(id, label, entered);
        if index == 0
            && let Some(storage) = &line.storage
            && let Some(priority) = random_priority(&mut world.random)
        {
            world.add_label(
                id,
                &format!("{}{priority}", storage.priority_prefix),
                entered,
            );
        }
    }
    id
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{DEVELOPMENT, example_now, example_setup};

    #[test]
    fn the_item_ends_on_the_last_step_with_ordered_history_inside_the_floor() {
        let setup = example_setup();
        let mut world = World::new(5);
        let now = example_now();
        let floor = now - Duration::days(60);
        let journey = Journey {
            line_index: DEVELOPMENT,
            through_step: Some(2),
            entered_last_at: now - Duration::days(1),
            feature: None,
            assigned: true,
        };
        let id = create_item_with_journey(&mut world, &setup, &journey, floor);
        let issue = world.issue(id);
        assert!(issue.labels.contains(&"dev::test".to_string()));
        assert!(!issue.labels.contains(&"dev::review".to_string()));
        assert!(!issue.labels.contains(&"dev::backlog".to_string()));
        assert_eq!(issue.assignees.len(), 1);
        let changes: Vec<_> = world
            .label_changes
            .iter()
            .filter(|c| c.issue_id == id)
            .collect();
        assert!(changes.windows(2).all(|pair| pair[0].at <= pair[1].at));
        assert!(changes.iter().all(|change| change.at >= floor));
        assert_eq!(
            world.label_added_at(id, "dev::test"),
            journey.entered_last_at + Duration::seconds(1)
        );
    }

    #[test]
    fn an_item_still_in_storage_has_only_its_storage_label_and_maybe_a_priority() {
        let setup = example_setup();
        let mut world = World::new(5);
        let now = example_now();
        let journey = Journey {
            line_index: DEVELOPMENT,
            through_step: None,
            entered_last_at: now - Duration::days(10),
            feature: None,
            assigned: true,
        };
        let id = create_item_with_journey(&mut world, &setup, &journey, now - Duration::days(60));
        let issue = world.issue(id);
        assert!(issue.labels.contains(&"dev::backlog".to_string()));
        assert!(issue.labels.len() <= 2);
        assert!(issue.assignees.is_empty());
    }
}
