//! Where a work item is: at the step whose label it carries, in an exit, in the storage or in a parked tank of a line that
//! takes it, or not on the floor at all.

use chrono::{DateTime, Utc};
use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::label_change::LabelChange;
use factory_domain::storage::Storage;
use factory_domain::work_item::WorkItem;

use crate::label_added_at::label_added_at;
use crate::line_taking_work_item::{TakingLine, first_taking_lines, line_takes, steps_of};
use crate::step_address::StepAddress;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WorkItemPosition {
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
pub fn work_item_position(
    floor_configuration: &FloorConfiguration,
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> WorkItemPosition {
    let taking_lines: Vec<TakingLine<'_>> = first_taking_lines(floor_configuration, |line| {
        line_takes(floor_configuration, line, work_item)
    });
    // An item carrying an exit label left its line, whatever else it carries.
    position_in_exit(&taking_lines, work_item)
        // Set aside, wherever it was.
        .or_else(|| position_in_parked_tank(&taking_lines, work_item))
        // A step label wins over a storage label: the item has started.
        .or_else(|| position_at_step(&taking_lines, work_item, label_changes))
        .or_else(|| position_in_storage(&taking_lines, work_item, label_changes))
        .unwrap_or(WorkItemPosition::OffFloor)
}

fn position_in_exit(taking_lines: &[TakingLine], work_item: &WorkItem) -> Option<WorkItemPosition> {
    taking_lines.iter().find_map(|taking_line| {
        let exit_index: usize = taking_line
            .line
            .exits
            .iter()
            .position(|exit| work_item.labels.contains(&exit.label))?;
        Some(WorkItemPosition::InExit {
            line_index: taking_line.line_index,
            exit_index,
        })
    })
}

/// Among the tanks of a line, the first in file order whose label the item carries.
fn position_in_parked_tank(
    taking_lines: &[TakingLine],
    work_item: &WorkItem,
) -> Option<WorkItemPosition> {
    taking_lines.iter().find_map(|taking_line| {
        let parked_tank_index: usize = taking_line
            .line
            .parked
            .iter()
            .position(|parked_tank| work_item.labels.contains(&parked_tank.label))?;
        Some(WorkItemPosition::Parked {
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
) -> Option<WorkItemPosition> {
    let steps_carried: Vec<(StepAddress, DateTime<Utc>)> = steps_of(taking_lines)
        .filter(|(_, step)| work_item.labels.contains(&step.label))
        .map(|(step_address, step)| {
            (
                step_address,
                label_added_at(work_item, &step.label, label_changes),
            )
        })
        .collect();
    let (step_address, entered_at): (StepAddress, DateTime<Utc>) = *steps_carried
        .iter()
        .max_by_key(|(_, entered_at)| *entered_at)?;
    Some(WorkItemPosition::AtStep {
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
) -> Option<WorkItemPosition> {
    taking_lines.iter().find_map(|taking_line| {
        let storage: &Storage = taking_line.line.storage.as_ref()?;
        if !work_item.labels.contains(&storage.label) {
            return None;
        }
        Some(WorkItemPosition::InStorage {
            line_index: taking_line.line_index,
            entered_at: label_added_at(work_item, &storage.label, label_changes),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    fn spec_and_two_step_dev_floor_configuration() -> FloorConfiguration {
        floor_configuration(vec![
            line("spec")
                .with_step(step("spec::draft"))
                .feeding("dev")
                .with_exit("spec::no-dev"),
            line("dev")
                .with_step(step("dev::doing"))
                .with_step(step("dev::review"))
                .with_storage("dev::backlog"),
        ])
    }

    #[test]
    fn a_work_item_with_one_step_label_is_at_that_step() {
        let work_item: WorkItem = work_item(1).labelled(&["dev::review", "bug"]);
        assert_eq!(
            work_item_position(
                &spec_and_two_step_dev_floor_configuration(),
                &work_item,
                &[]
            ),
            WorkItemPosition::AtStep {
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
    fn a_work_item_with_an_exit_label_is_in_that_exit() {
        let work_item: WorkItem = work_item(1).labelled(&["spec::no-dev", "spec::draft"]);
        assert_eq!(
            work_item_position(
                &spec_and_two_step_dev_floor_configuration(),
                &work_item,
                &[]
            ),
            WorkItemPosition::InExit {
                line_index: 0,
                exit_index: 0
            }
        );
    }

    #[test]
    fn a_work_item_with_no_label_of_a_line_is_off_the_floor() {
        let work_item: WorkItem = work_item(1).labelled(&["bug", "priority::high"]);
        assert_eq!(
            work_item_position(
                &spec_and_two_step_dev_floor_configuration(),
                &work_item,
                &[]
            ),
            WorkItemPosition::OffFloor
        );
    }

    #[test]
    fn a_work_item_with_the_storage_label_alone_is_stored_since_the_label_was_added() {
        let work_item: WorkItem = work_item(1).labelled(&["dev::backlog", "priority::2"]);
        let into_storage: LabelChange = added(1, "dev::backlog", december(9));
        assert_eq!(
            work_item_position(
                &spec_and_two_step_dev_floor_configuration(),
                &work_item,
                &[&into_storage]
            ),
            WorkItemPosition::InStorage {
                line_index: 1,
                entered_at: december(9)
            }
        );
    }

    #[test]
    fn a_step_label_wins_over_the_storage_label() {
        let work_item: WorkItem = work_item(1).labelled(&["dev::backlog", "spec::draft"]);
        assert!(matches!(
            work_item_position(
                &spec_and_two_step_dev_floor_configuration(),
                &work_item,
                &[]
            ),
            WorkItemPosition::AtStep { .. }
        ));
    }

    #[test]
    fn an_exit_label_wins_over_the_storage_label() {
        let work_item: WorkItem = work_item(1).labelled(&["dev::backlog", "spec::no-dev"]);
        assert_eq!(
            work_item_position(
                &spec_and_two_step_dev_floor_configuration(),
                &work_item,
                &[]
            ),
            WorkItemPosition::InExit {
                line_index: 0,
                exit_index: 0
            }
        );
    }

    #[test]
    fn two_step_labels_place_the_work_item_at_the_most_recent() {
        let work_item: WorkItem = work_item(1).labelled(&["spec::draft", "dev::doing"]);
        let into_draft: LabelChange = added(1, "spec::draft", december(9));
        let into_doing: LabelChange = added(1, "dev::doing", december(8));
        assert_eq!(
            work_item_position(
                &spec_and_two_step_dev_floor_configuration(),
                &work_item,
                &[&into_draft, &into_doing]
            ),
            WorkItemPosition::AtStep {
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
    fn floor_configuration_with_a_line_without_category() -> FloorConfiguration {
        floor_configuration(vec![
            line("spec")
                .with_step(step("spec::draft"))
                .feeding("dev")
                .with_exit("spec::no-dev")
                .in_category("cat::spec"),
            line("split").with_step(step("split::todo")).feeding("dev"),
            line("dev")
                .with_step(step("dev::doing"))
                .with_storage("dev::backlog")
                .in_category("cat::dev"),
        ])
    }

    #[test]
    fn on_a_line_with_a_category_the_step_label_and_the_category_place_the_work_item() {
        let work_item: WorkItem = work_item(1).labelled(&["cat::dev", "dev::doing"]);
        assert!(matches!(
            work_item_position(
                &floor_configuration_with_a_line_without_category(),
                &work_item,
                &[]
            ),
            WorkItemPosition::AtStep {
                step_address: StepAddress {
                    line_index: 2,
                    step_index: 0
                },
                ..
            }
        ));
    }

    #[test]
    fn on_a_line_with_a_category_the_step_label_alone_does_not_place_the_work_item() {
        let work_item: WorkItem = work_item(1).labelled(&["dev::doing"]);
        assert_eq!(
            work_item_position(
                &floor_configuration_with_a_line_without_category(),
                &work_item,
                &[]
            ),
            WorkItemPosition::OffFloor
        );
    }

    #[test]
    fn on_a_line_with_a_category_the_storage_label_alone_does_not_store_the_work_item() {
        assert_eq!(
            work_item_position(
                &floor_configuration_with_a_line_without_category(),
                &work_item(1).labelled(&["dev::backlog"]),
                &[]
            ),
            WorkItemPosition::OffFloor
        );
        assert!(matches!(
            work_item_position(
                &floor_configuration_with_a_line_without_category(),
                &work_item(2).labelled(&["cat::dev", "dev::backlog"]),
                &[]
            ),
            WorkItemPosition::InStorage { line_index: 2, .. }
        ));
    }

    #[test]
    fn on_a_line_with_a_category_the_exit_label_alone_does_not_count_in_the_exit() {
        assert_eq!(
            work_item_position(
                &floor_configuration_with_a_line_without_category(),
                &work_item(1).labelled(&["spec::no-dev"]),
                &[]
            ),
            WorkItemPosition::OffFloor
        );
        assert_eq!(
            work_item_position(
                &floor_configuration_with_a_line_without_category(),
                &work_item(2).labelled(&["cat::spec", "spec::no-dev"]),
                &[]
            ),
            WorkItemPosition::InExit {
                line_index: 0,
                exit_index: 0
            }
        );
    }

    #[test]
    fn on_a_line_without_a_category_the_step_label_alone_places_the_work_item() {
        let work_item: WorkItem = work_item(1).labelled(&["split::todo"]);
        assert!(matches!(
            work_item_position(
                &floor_configuration_with_a_line_without_category(),
                &work_item,
                &[]
            ),
            WorkItemPosition::AtStep {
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
        let work_item: WorkItem =
            work_item(1).labelled(&["cat::spec", "spec::draft", "dev::doing"]);
        let into_doing: LabelChange = added(1, "dev::doing", december(9));
        assert_eq!(
            work_item_position(
                &floor_configuration_with_a_line_without_category(),
                &work_item,
                &[&into_doing]
            ),
            WorkItemPosition::AtStep {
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
        let work_item: WorkItem = work_item(1).labelled(&["kind::bug", "bug::new"]);
        assert!(matches!(
            work_item_position(&bugs_dev_and_support_floor_configuration(), &work_item, &[]),
            WorkItemPosition::InStorage { line_index: 0, .. }
        ));
    }

    #[test]
    fn a_bug_carrying_the_category_of_another_line_is_not_on_the_bugs_line() {
        // A development ticket that is also a bug: its `bug::new` label does not store it with the bugs.
        let work_item: WorkItem = work_item(1).labelled(&["kind::bug", "cat::dev", "bug::new"]);
        assert_eq!(
            work_item_position(&bugs_dev_and_support_floor_configuration(), &work_item, &[]),
            WorkItemPosition::OffFloor
        );
    }

    #[test]
    fn a_bug_carrying_the_category_of_another_line_is_at_its_step_on_that_line() {
        let work_item: WorkItem = work_item(1).labelled(&["kind::bug", "cat::dev", "dev::doing"]);
        assert_eq!(
            work_item_position(&bugs_dev_and_support_floor_configuration(), &work_item, &[]),
            WorkItemPosition::AtStep {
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
    fn a_step_label_shared_by_two_lines_places_the_work_item_on_the_line_of_its_category() {
        let step_of: fn(&[&str]) -> Option<StepAddress> = |labels: &[&str]| match work_item_position(
            &bugs_dev_and_support_floor_configuration(),
            &work_item(1).labelled(labels),
            &[],
        ) {
            WorkItemPosition::AtStep {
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
        match work_item_position(&support_belts_floor_configuration(), work_item, &[]) {
            WorkItemPosition::AtStep {
                step_address,
                several_steps,
                ..
            } => {
                // One line only takes the item, although three carry the label.
                assert!(!several_steps);
                Some(step_address.line_index)
            }
            WorkItemPosition::InStorage { line_index, .. } => Some(line_index),
            _ => None,
        }
    }

    /// dev names the category `cat::dev` and parks `dev::stale`, then `waiting::client`; ops names no category and parks `ops::later`.
    fn floor_configuration_with_three_parked_tanks() -> FloorConfiguration {
        floor_configuration(vec![
            line("dev")
                .with_step(step("dev::doing"))
                .with_storage("dev::backlog")
                .in_category("cat::dev")
                .with_parked_tank("dev::stale")
                .with_parked_tank("waiting::client"),
            line("ops")
                .with_step(step("ops::doing"))
                .with_parked_tank("ops::later"),
        ])
    }

    #[test]
    fn a_work_item_with_the_category_and_the_parked_label_of_a_line_is_parked_on_it() {
        let work_item: WorkItem = work_item(1).labelled(&["cat::dev", "dev::stale"]);
        assert_eq!(
            work_item_position(
                &floor_configuration_with_three_parked_tanks(),
                &work_item,
                &[]
            ),
            WorkItemPosition::Parked {
                line_index: 0,
                parked_tank_index: 0
            }
        );
    }

    #[test]
    fn the_parked_label_wins_over_a_step_or_storage_label_of_the_line() {
        let at_step: WorkItem = work_item(1).labelled(&["cat::dev", "dev::stale", "dev::doing"]);
        let stored: WorkItem = work_item(2).labelled(&["cat::dev", "dev::stale", "dev::backlog"]);
        for work_item in [at_step, stored] {
            assert_eq!(
                work_item_position(
                    &floor_configuration_with_three_parked_tanks(),
                    &work_item,
                    &[]
                ),
                WorkItemPosition::Parked {
                    line_index: 0,
                    parked_tank_index: 0
                }
            );
        }
    }

    #[test]
    fn a_work_item_with_the_label_of_the_second_tank_of_a_line_is_parked_in_that_tank() {
        let work_item: WorkItem = work_item(1).labelled(&["cat::dev", "waiting::client"]);
        assert_eq!(
            work_item_position(
                &floor_configuration_with_three_parked_tanks(),
                &work_item,
                &[]
            ),
            WorkItemPosition::Parked {
                line_index: 0,
                parked_tank_index: 1
            }
        );
    }

    #[test]
    fn a_work_item_with_the_labels_of_two_tanks_of_a_line_is_parked_in_the_first() {
        let work_item: WorkItem =
            work_item(1).labelled(&["waiting::client", "cat::dev", "dev::stale"]);
        assert_eq!(
            work_item_position(
                &floor_configuration_with_three_parked_tanks(),
                &work_item,
                &[]
            ),
            WorkItemPosition::Parked {
                line_index: 0,
                parked_tank_index: 0
            }
        );
    }

    #[test]
    fn the_parked_label_without_the_category_of_the_line_parks_nothing() {
        let work_item: WorkItem = work_item(1).labelled(&["dev::stale"]);
        assert_eq!(
            work_item_position(
                &floor_configuration_with_three_parked_tanks(),
                &work_item,
                &[]
            ),
            WorkItemPosition::OffFloor
        );
    }

    #[test]
    fn a_line_naming_no_category_parks_on_its_parked_label_alone() {
        let work_item: WorkItem = work_item(1).labelled(&["ops::later"]);
        assert_eq!(
            work_item_position(
                &floor_configuration_with_three_parked_tanks(),
                &work_item,
                &[]
            ),
            WorkItemPosition::Parked {
                line_index: 1,
                parked_tank_index: 0
            }
        );
    }

    #[test]
    fn among_belts_sharing_a_parked_label_a_work_item_is_parked_on_the_first_that_takes_it() {
        let mut floor_configuration: FloorConfiguration = support_belts_floor_configuration();
        floor_configuration.lines = floor_configuration
            .lines
            .into_iter()
            .map(|belt| belt.with_parked_tank("support::stale"))
            .collect();
        let parked_on =
            |work_item: &WorkItem| work_item_position(&floor_configuration, work_item, &[]);
        let of_haropa: WorkItem =
            work_item(1).labelled(&["cat::support", "support::stale", "Haropa"]);
        assert_eq!(
            parked_on(&of_haropa),
            WorkItemPosition::Parked {
                line_index: 1,
                parked_tank_index: 0
            }
        );
        assert_eq!(
            parked_on(&of_haropa.created_by_email()),
            WorkItemPosition::Parked {
                line_index: 0,
                parked_tank_index: 0
            }
        );
        let of_nobody: WorkItem = work_item(2).labelled(&["cat::support", "support::stale"]);
        assert_eq!(
            parked_on(&of_nobody),
            WorkItemPosition::Parked {
                line_index: 2,
                parked_tank_index: 0
            }
        );
    }

    #[test]
    fn a_work_item_of_a_client_is_on_the_belt_of_that_client() {
        let work_item: WorkItem =
            work_item(1).labelled(&["cat::support", "support::doing", "Haropa"]);
        assert_eq!(belt_of(&work_item), Some(1));
    }

    #[test]
    fn the_client_is_also_told_by_the_project() {
        let work_item: WorkItem = work_item(1)
            .labelled(&["cat::support", "support::doing"])
            .in_project("acme/clients/haropa/support");
        assert_eq!(belt_of(&work_item), Some(1));
    }

    #[test]
    fn a_work_item_of_a_client_created_by_email_is_on_the_email_belt() {
        let work_item: WorkItem = work_item(1)
            .labelled(&["cat::support", "support::doing", "Haropa"])
            .created_by_email();
        assert_eq!(belt_of(&work_item), Some(0));
    }

    #[test]
    fn a_work_item_of_no_listed_client_is_on_the_shared_belt_by_email_or_not() {
        let work_item: WorkItem = work_item(1).labelled(&["cat::support", "support::doing"]);
        assert_eq!(belt_of(&work_item), Some(2));
        assert_eq!(belt_of(&work_item.created_by_email()), Some(2));
    }

    #[test]
    fn the_storage_of_a_belt_takes_the_same_work_items_as_its_steps() {
        let stored: WorkItem = work_item(1).labelled(&["cat::support", "support::new", "Haropa"]);
        assert_eq!(belt_of(&stored), Some(1));
        assert_eq!(belt_of(&stored.created_by_email()), Some(0));
        assert_eq!(
            belt_of(&work_item(2).labelled(&["cat::support", "support::new"])),
            Some(2)
        );
    }
}
