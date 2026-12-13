use crate::world::random::Random;
use crate::world::simulated_issue::SimulatedIssue;

/// The priority of a newly stored item: 1 to 4, or none for about one item in seven.
pub fn random_priority(random: &mut Random) -> Option<u32> {
    if random.chance(14) {
        return None;
    }
    Some(match random.below(100) {
        0..=9 => 1,
        10..=34 => 2,
        35..=69 => 3,
        _ => 4,
    })
}

/// The number in the item's priority label; an item without one comes after all others.
pub fn priority_of(issue: &SimulatedIssue, priority_prefix: &str) -> u32 {
    issue
        .labels
        .iter()
        .filter_map(|label| label.strip_prefix(priority_prefix)?.parse().ok())
        .min()
        .unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::world_state::World;

    #[test]
    fn the_priority_is_read_from_the_label_and_missing_comes_last() {
        let mut world = World::new(1);
        let id = world.create_issue("g/p", "t".into(), vec![], chrono::Utc::now());
        assert_eq!(priority_of(world.issue(id), "priority::"), u32::MAX);
        world.add_label(id, "priority::3", chrono::Utc::now());
        assert_eq!(priority_of(world.issue(id), "priority::"), 3);
    }

    #[test]
    fn random_priorities_cover_one_to_four_and_none() {
        let mut random = Random::new(3);
        let seen: Vec<_> = (0..400).map(|_| random_priority(&mut random)).collect();
        for wanted in [None, Some(1), Some(2), Some(3), Some(4)] {
            assert!(seen.contains(&wanted), "{wanted:?}");
        }
    }
}
