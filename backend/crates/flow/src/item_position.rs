//! Where a work item is: at the step whose label it carries, in an exit, in the storage or in a parked tank of a line that
//! takes it, or not on the floor at all.

use chrono::{DateTime, Utc};
use factory_domain::factory::Factory;
use factory_domain::label_change::LabelChange;
use factory_domain::work_item::WorkItem;

use crate::label_added_at::label_added_at;
use crate::line_taking_work_item::{TakingLine, first_taking_lines, line_takes, steps_of};
use crate::step_address::StepAddress;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ItemPosition {
    AtStep {
        step_address: StepAddress,
        entered_at: DateTime<Utc>,
        /// The item carries two or more step labels; it is placed at the one it entered last.
        several_steps: bool,
    },
    InExit {
        line_index: usize,
        exit_index: usize,
    },
    /// Not started: waiting in the storage of the line, since `entered_at`.
    InStorage {
        line_index: usize,
        entered_at: DateTime<Utc>,
    },
    /// Set aside in a parked tank of the line, named by its position among them.
    Parked {
        line_index: usize,
        parked_tank_index: usize,
    },
    OffFloor,
}

/// Only the labels of the lines that take the item count.
pub fn item_position(
    factory: &Factory,
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> ItemPosition {
    let taking_lines = first_taking_lines(factory, |line| line_takes(factory, line, work_item));
    // An item carrying an exit label left its line, whatever else it carries.
    position_in_exit(&taking_lines, work_item)
        // Set aside, wherever it was.
        .or_else(|| position_in_parked_tank(&taking_lines, work_item))
        // A step label wins over a storage label: the item has started.
        .or_else(|| position_at_step(&taking_lines, work_item, label_changes))
        .or_else(|| position_in_storage(&taking_lines, work_item, label_changes))
        .unwrap_or(ItemPosition::OffFloor)
}

fn position_in_exit(taking_lines: &[TakingLine], work_item: &WorkItem) -> Option<ItemPosition> {
    taking_lines.iter().find_map(|taking_line| {
        let exit_index = taking_line
            .line
            .exits
            .iter()
            .position(|exit| work_item.labels.contains(&exit.label))?;
        Some(ItemPosition::InExit {
            line_index: taking_line.line_index,
            exit_index,
        })
    })
}

/// Among the tanks of a line, the first in file order whose label the item carries.
fn position_in_parked_tank(
    taking_lines: &[TakingLine],
    work_item: &WorkItem,
) -> Option<ItemPosition> {
    taking_lines.iter().find_map(|taking_line| {
        let parked_tank_index = taking_line
            .line
            .parked
            .iter()
            .position(|parked_tank| work_item.labels.contains(&parked_tank.label))?;
        Some(ItemPosition::Parked {
            line_index: taking_line.line_index,
            parked_tank_index,
        })
    })
}

/// Among several step labels, the one added last; on a tie, the later step in file order.
fn position_at_step(
    taking_lines: &[TakingLine],
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> Option<ItemPosition> {
    let steps_carried: Vec<(StepAddress, DateTime<Utc>)> = steps_of(taking_lines)
        .filter(|(_, step)| work_item.labels.contains(&step.label))
        .map(|(step_address, step)| {
            (
                step_address,
                label_added_at(work_item, &step.label, label_changes),
            )
        })
        .collect();
    let (step_address, entered_at) = *steps_carried
        .iter()
        .max_by_key(|(_, entered_at)| *entered_at)?;
    Some(ItemPosition::AtStep {
        step_address,
        entered_at,
        several_steps: steps_carried.len() > 1,
    })
}

/// Among the storages of several lines, the first in file order.
fn position_in_storage(
    taking_lines: &[TakingLine],
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> Option<ItemPosition> {
    taking_lines.iter().find_map(|taking_line| {
        let storage = taking_line.line.storage.as_ref()?;
        if !work_item.labels.contains(&storage.label) {
            return None;
        }
        Some(ItemPosition::InStorage {
            line_index: taking_line.line_index,
            entered_at: label_added_at(work_item, &storage.label, label_changes),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        added, by_email, category_first, december, ends, factory, feeds, line, step, support_belts,
        with_category, with_exit, with_parked, with_storage, work_item,
    };

    fn two_lines() -> Factory {
        factory(vec![
            with_exit(
                line("spec", vec![step("spec::draft", 1, 1.0)], feeds("dev")),
                "spec::no-dev",
            ),
            with_storage(
                line(
                    "dev",
                    vec![step("dev::doing", 1, 1.0), step("dev::review", 1, 1.0)],
                    ends(),
                ),
                "dev::backlog",
                None,
            ),
        ])
    }

    #[test]
    fn one_step_label_places_the_item_there() {
        let work_item = work_item(1, &["dev::review", "bug"]);
        assert_eq!(
            item_position(&two_lines(), &work_item, &[]),
            ItemPosition::AtStep {
                step_address: StepAddress {
                    line_index: 1,
                    step_index: 1
                },
                entered_at: work_item.created_at,
                several_steps: false,
            }
        );
    }

    #[test]
    fn exit_label_counts_in_the_exit() {
        let work_item = work_item(1, &["spec::no-dev", "spec::draft"]);
        assert_eq!(
            item_position(&two_lines(), &work_item, &[]),
            ItemPosition::InExit {
                line_index: 0,
                exit_index: 0
            }
        );
    }

    #[test]
    fn no_line_label_is_off_the_floor() {
        let work_item = work_item(1, &["bug", "priority::high"]);
        assert_eq!(
            item_position(&two_lines(), &work_item, &[]),
            ItemPosition::OffFloor
        );
    }

    #[test]
    fn storage_label_alone_puts_the_item_in_the_storage_since_the_label_was_added() {
        let work_item = work_item(1, &["dev::backlog", "priority::2"]);
        let stored = added(1, "dev::backlog", december(9));
        assert_eq!(
            item_position(&two_lines(), &work_item, &[&stored]),
            ItemPosition::InStorage {
                line_index: 1,
                entered_at: december(9)
            }
        );
    }

    #[test]
    fn a_step_label_wins_over_the_storage_label() {
        let work_item = work_item(1, &["dev::backlog", "spec::draft"]);
        assert!(matches!(
            item_position(&two_lines(), &work_item, &[]),
            ItemPosition::AtStep { .. }
        ));
    }

    #[test]
    fn an_exit_label_wins_over_the_storage_label() {
        let work_item = work_item(1, &["dev::backlog", "spec::no-dev"]);
        assert_eq!(
            item_position(&two_lines(), &work_item, &[]),
            ItemPosition::InExit {
                line_index: 0,
                exit_index: 0
            }
        );
    }

    #[test]
    fn two_step_labels_place_the_item_at_the_most_recent() {
        let work_item = work_item(1, &["spec::draft", "dev::doing"]);
        let into_draft = added(1, "spec::draft", december(9));
        let into_doing = added(1, "dev::doing", december(8));
        assert_eq!(
            item_position(&two_lines(), &work_item, &[&into_draft, &into_doing]),
            ItemPosition::AtStep {
                step_address: StepAddress {
                    line_index: 0,
                    step_index: 0
                },
                entered_at: december(9),
                several_steps: true,
            }
        );
    }

    /// spec (category `cat::spec`, an exit) feeds dev (category `cat::dev`, a storage); split has no category.
    fn categorised() -> Factory {
        factory(vec![
            with_category(
                with_exit(
                    line("spec", vec![step("spec::draft", 1, 1.0)], feeds("dev")),
                    "spec::no-dev",
                ),
                "cat::spec",
            ),
            line("split", vec![step("split::todo", 1, 1.0)], feeds("dev")),
            with_category(
                with_storage(
                    line("dev", vec![step("dev::doing", 1, 1.0)], ends()),
                    "dev::backlog",
                    None,
                ),
                "cat::dev",
            ),
        ])
    }

    #[test]
    fn on_a_line_with_a_category_the_step_label_and_the_category_place_the_item() {
        let work_item = work_item(1, &["cat::dev", "dev::doing"]);
        assert!(matches!(
            item_position(&categorised(), &work_item, &[]),
            ItemPosition::AtStep {
                step_address: StepAddress {
                    line_index: 2,
                    step_index: 0
                },
                ..
            }
        ));
    }

    #[test]
    fn on_a_line_with_a_category_the_step_label_alone_does_not_place_the_item() {
        let work_item = work_item(1, &["dev::doing"]);
        assert_eq!(
            item_position(&categorised(), &work_item, &[]),
            ItemPosition::OffFloor
        );
    }

    #[test]
    fn on_a_line_with_a_category_the_storage_label_alone_does_not_store_the_item() {
        assert_eq!(
            item_position(&categorised(), &work_item(1, &["dev::backlog"]), &[]),
            ItemPosition::OffFloor
        );
        assert!(matches!(
            item_position(
                &categorised(),
                &work_item(2, &["cat::dev", "dev::backlog"]),
                &[]
            ),
            ItemPosition::InStorage { line_index: 2, .. }
        ));
    }

    #[test]
    fn on_a_line_with_a_category_the_exit_label_alone_does_not_count_in_the_exit() {
        assert_eq!(
            item_position(&categorised(), &work_item(1, &["spec::no-dev"]), &[]),
            ItemPosition::OffFloor
        );
        assert_eq!(
            item_position(
                &categorised(),
                &work_item(2, &["cat::spec", "spec::no-dev"]),
                &[]
            ),
            ItemPosition::InExit {
                line_index: 0,
                exit_index: 0
            }
        );
    }

    #[test]
    fn on_a_line_without_a_category_the_step_label_alone_places_the_item() {
        let work_item = work_item(1, &["split::todo"]);
        assert!(matches!(
            item_position(&categorised(), &work_item, &[]),
            ItemPosition::AtStep {
                step_address: StepAddress {
                    line_index: 1,
                    step_index: 0
                },
                ..
            }
        ));
    }

    #[test]
    fn a_step_label_without_its_category_does_not_count_as_a_second_step() {
        // The category of spec and a step of each line: only the step of spec places the item.
        let work_item = work_item(1, &["cat::spec", "spec::draft", "dev::doing"]);
        let into_doing = added(1, "dev::doing", december(9));
        assert_eq!(
            item_position(&categorised(), &work_item, &[&into_doing]),
            ItemPosition::AtStep {
                step_address: StepAddress {
                    line_index: 0,
                    step_index: 0
                },
                entered_at: work_item.created_at,
                several_steps: false,
            }
        );
    }

    #[test]
    fn a_work_item_that_is_only_a_bug_is_on_the_bugs_line() {
        let work_item = work_item(1, &["kind::bug", "bug::new"]);
        assert!(matches!(
            item_position(&category_first(), &work_item, &[]),
            ItemPosition::InStorage { line_index: 0, .. }
        ));
    }

    #[test]
    fn a_bug_carrying_the_category_of_another_line_is_not_on_the_bugs_line() {
        // A development ticket that is also a bug: its `bug::new` label does not store it with the bugs.
        let work_item = work_item(1, &["kind::bug", "cat::dev", "bug::new"]);
        assert_eq!(
            item_position(&category_first(), &work_item, &[]),
            ItemPosition::OffFloor
        );
    }

    #[test]
    fn a_bug_carrying_the_category_of_another_line_is_at_its_step_on_that_line() {
        let work_item = work_item(1, &["kind::bug", "cat::dev", "dev::doing"]);
        assert_eq!(
            item_position(&category_first(), &work_item, &[]),
            ItemPosition::AtStep {
                step_address: StepAddress {
                    line_index: 1,
                    step_index: 0
                },
                entered_at: work_item.created_at,
                several_steps: false,
            }
        );
    }

    #[test]
    fn a_step_label_shared_by_two_lines_places_the_item_on_the_line_of_its_category() {
        let step_of =
            |labels: &[&str]| match item_position(&category_first(), &work_item(1, labels), &[]) {
                ItemPosition::AtStep {
                    step_address,
                    several_steps,
                    ..
                } => {
                    assert!(!several_steps);
                    Some(step_address)
                }
                _ => None,
            };
        // A support request waiting for the release that fixes it.
        assert_eq!(
            step_of(&["cat::support", "dev::go-prod"]),
            Some(StepAddress {
                line_index: 2,
                step_index: 1
            })
        );
        assert_eq!(
            step_of(&["cat::dev", "dev::go-prod"]),
            Some(StepAddress {
                line_index: 1,
                step_index: 1
            })
        );
        // Both categories: the first of the two lines in file order.
        assert_eq!(
            step_of(&["cat::support", "cat::dev", "dev::go-prod"]),
            Some(StepAddress {
                line_index: 1,
                step_index: 1
            })
        );
    }

    fn belt_of(work_item: &WorkItem) -> Option<usize> {
        match item_position(&support_belts(), work_item, &[]) {
            ItemPosition::AtStep {
                step_address,
                several_steps,
                ..
            } => {
                // One line only takes the item, although three carry the label.
                assert!(!several_steps);
                Some(step_address.line_index)
            }
            ItemPosition::InStorage { line_index, .. } => Some(line_index),
            _ => None,
        }
    }

    /// dev names the category `cat::dev` and parks `dev::stale`, then `waiting::client`; ops names no category and parks `ops::later`.
    fn parking() -> Factory {
        let mut factory = parking_once();
        factory.lines[0] = with_parked(factory.lines[0].clone(), "waiting::client");
        factory
    }

    fn parking_once() -> Factory {
        factory(vec![
            with_parked(
                with_category(
                    with_storage(
                        line("dev", vec![step("dev::doing", 1, 1.0)], ends()),
                        "dev::backlog",
                        None,
                    ),
                    "cat::dev",
                ),
                "dev::stale",
            ),
            with_parked(
                line("ops", vec![step("ops::doing", 1, 1.0)], ends()),
                "ops::later",
            ),
        ])
    }

    #[test]
    fn an_item_with_the_category_and_the_parked_label_of_a_line_is_parked_on_it() {
        let work_item = work_item(1, &["cat::dev", "dev::stale"]);
        assert_eq!(
            item_position(&parking(), &work_item, &[]),
            ItemPosition::Parked {
                line_index: 0,
                parked_tank_index: 0
            }
        );
    }

    #[test]
    fn the_parked_label_wins_over_a_step_or_storage_label_of_the_line() {
        let at_step = work_item(1, &["cat::dev", "dev::stale", "dev::doing"]);
        let stored = work_item(2, &["cat::dev", "dev::stale", "dev::backlog"]);
        for work_item in [at_step, stored] {
            assert_eq!(
                item_position(&parking(), &work_item, &[]),
                ItemPosition::Parked {
                    line_index: 0,
                    parked_tank_index: 0
                }
            );
        }
    }

    #[test]
    fn an_item_with_the_label_of_the_second_tank_of_a_line_is_parked_in_that_tank() {
        let work_item = work_item(1, &["cat::dev", "waiting::client"]);
        assert_eq!(
            item_position(&parking(), &work_item, &[]),
            ItemPosition::Parked {
                line_index: 0,
                parked_tank_index: 1
            }
        );
    }

    #[test]
    fn an_item_with_the_labels_of_two_tanks_of_a_line_is_parked_in_the_first() {
        let work_item = work_item(1, &["waiting::client", "cat::dev", "dev::stale"]);
        assert_eq!(
            item_position(&parking(), &work_item, &[]),
            ItemPosition::Parked {
                line_index: 0,
                parked_tank_index: 0
            }
        );
    }

    #[test]
    fn the_parked_label_without_the_category_of_the_line_parks_nothing() {
        let work_item = work_item(1, &["dev::stale"]);
        assert_eq!(
            item_position(&parking(), &work_item, &[]),
            ItemPosition::OffFloor
        );
    }

    #[test]
    fn a_line_naming_no_category_parks_on_its_parked_label_alone() {
        let work_item = work_item(1, &["ops::later"]);
        assert_eq!(
            item_position(&parking(), &work_item, &[]),
            ItemPosition::Parked {
                line_index: 1,
                parked_tank_index: 0
            }
        );
    }

    #[test]
    fn among_belts_sharing_a_parked_label_an_item_is_parked_on_the_first_that_takes_it() {
        let mut belts = support_belts();
        belts.lines = belts
            .lines
            .into_iter()
            .map(|belt| with_parked(belt, "support::stale"))
            .collect();
        let parked_on = |work_item: &WorkItem| item_position(&belts, work_item, &[]);
        let of_haropa = work_item(1, &["cat::support", "support::stale", "Haropa"]);
        assert_eq!(
            parked_on(&of_haropa),
            ItemPosition::Parked {
                line_index: 1,
                parked_tank_index: 0
            }
        );
        assert_eq!(
            parked_on(&by_email(of_haropa)),
            ItemPosition::Parked {
                line_index: 0,
                parked_tank_index: 0
            }
        );
        let of_nobody = work_item(2, &["cat::support", "support::stale"]);
        assert_eq!(
            parked_on(&of_nobody),
            ItemPosition::Parked {
                line_index: 2,
                parked_tank_index: 0
            }
        );
    }

    #[test]
    fn a_work_item_of_a_client_is_on_the_belt_of_that_client() {
        let work_item = work_item(1, &["cat::support", "support::doing", "Haropa"]);
        assert_eq!(belt_of(&work_item), Some(1));
    }

    #[test]
    fn the_client_is_also_told_by_the_project() {
        let mut work_item = work_item(1, &["cat::support", "support::doing"]);
        work_item.project_path = "acme/clients/haropa/support".to_string();
        assert_eq!(belt_of(&work_item), Some(1));
    }

    #[test]
    fn a_work_item_of_a_client_created_by_email_is_on_the_email_belt() {
        let work_item = by_email(work_item(1, &["cat::support", "support::doing", "Haropa"]));
        assert_eq!(belt_of(&work_item), Some(0));
    }

    #[test]
    fn a_work_item_of_no_listed_client_is_on_the_shared_belt_by_email_or_not() {
        let work_item = work_item(1, &["cat::support", "support::doing"]);
        assert_eq!(belt_of(&work_item), Some(2));
        assert_eq!(belt_of(&by_email(work_item)), Some(2));
    }

    #[test]
    fn the_storage_of_a_belt_takes_the_same_work_items_as_its_steps() {
        let stored = work_item(1, &["cat::support", "support::new", "Haropa"]);
        assert_eq!(belt_of(&stored), Some(1));
        assert_eq!(belt_of(&by_email(stored)), Some(0));
        assert_eq!(
            belt_of(&work_item(2, &["cat::support", "support::new"])),
            Some(2)
        );
    }
}
