use crate::world::issue::Issue;
use crate::world::random::Random;

const NO_PRIORITY_CHANCE_PERCENT: usize = 14;

/// How many in a hundred of the issues stored with a priority get this one.
struct PriorityShare {
    priority_number: u32,
    share_percent: usize,
}

/// The shares add up to 100.
const PRIORITY_SHARES: [PriorityShare; 4] = [
    PriorityShare {
        priority_number: 1,
        share_percent: 10,
    },
    PriorityShare {
        priority_number: 2,
        share_percent: 25,
    },
    PriorityShare {
        priority_number: 3,
        share_percent: 35,
    },
    PriorityShare {
        priority_number: 4,
        share_percent: 30,
    },
];

/// The priority of a newly stored issue; `None` for an issue stored without one.
pub fn random_priority_number(random: &mut Random) -> Option<u32> {
    let lacks_priority: bool = random.chance(NO_PRIORITY_CHANCE_PERCENT);
    if lacks_priority {
        return None;
    }
    let percent_drawn: usize = random.percent_drawn();
    let mut percent_reached: usize = 0;
    for priority_share in &PRIORITY_SHARES {
        percent_reached += priority_share.share_percent;
        if percent_drawn < percent_reached {
            return Some(priority_share.priority_number);
        }
    }
    unreachable!("the shares of the priorities add up to 100")
}

/// The number in the issue's priority label (the lowest when it has several); `None` when it has no such label.
pub fn priority_number_of(issue: &Issue, priority_prefix: &str) -> Option<u32> {
    issue
        .labels
        .iter()
        .filter_map(|label| label.after_prefix(priority_prefix)?.parse().ok())
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{example_now, issue_created_at};
    use crate::world::World;

    fn priority_number_with_labels(labels: &[&str]) -> Option<u32> {
        let mut world: World = World::new(1);
        let issue_id: i64 = issue_created_at(example_now())
            .labelled(labels)
            .add_to(&mut world);
        priority_number_of(world.issue(issue_id), "priority::")
    }

    #[test]
    fn the_priority_is_the_number_in_the_label() {
        assert_eq!(
            priority_number_with_labels(&["dev::backlog", "priority::3"]),
            Some(3)
        );
    }

    #[test]
    fn an_issue_without_a_priority_label_has_no_priority() {
        assert_eq!(priority_number_with_labels(&["dev::backlog"]), None);
    }

    #[test]
    fn every_priority_and_the_lack_of_one_are_drawn() {
        let mut random: Random = Random::new(3);
        let drawn_priority_numbers: Vec<Option<u32>> = (0..400)
            .map(|_| random_priority_number(&mut random))
            .collect();
        for priority_number in [None, Some(1), Some(2), Some(3), Some(4)] {
            assert!(
                drawn_priority_numbers.contains(&priority_number),
                "{priority_number:?}"
            );
        }
    }
}
