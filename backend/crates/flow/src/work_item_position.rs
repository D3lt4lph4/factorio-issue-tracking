//! Where a work item is: at the step whose label it carries, in an exit, in the storage or in a parked tank of a line that
//! takes it, or not on the floor at all.

use chrono::{DateTime, Utc};
use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::label_change::LabelChange;
use factory_domain::line::Exit;
use factory_domain::line::Line;
use factory_domain::line::ParkedTank;
use factory_domain::step::Step;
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
    let taking_lines: Vec<TakingLine<'_>> =
        first_taking_lines(floor_configuration, |line: &Line| {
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
    taking_lines
        .iter()
        .find_map(|taking_line: &TakingLine<'_>| {
            let exit_index: usize = taking_line
                .line
                .exits
                .iter()
                .position(|exit: &Exit| work_item.labels.contains(&exit.label))?;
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
    taking_lines
        .iter()
        .find_map(|taking_line: &TakingLine<'_>| {
            let parked_tank_index: usize =
                taking_line
                    .line
                    .parked
                    .iter()
                    .position(|parked_tank: &ParkedTank| {
                        work_item.labels.contains(&parked_tank.label)
                    })?;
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
        .filter(|(_, step): &(StepAddress, &Step)| work_item.labels.contains(&step.label))
        .map(|(step_address, step): (StepAddress, &Step)| {
            (
                step_address,
                label_added_at(work_item, &step.label, label_changes),
            )
        })
        .collect();
    let (step_address, entered_at): (StepAddress, DateTime<Utc>) = *steps_carried
        .iter()
        .max_by_key(|(_, entered_at): &&(StepAddress, DateTime<Utc>)| *entered_at)?;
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
    taking_lines
        .iter()
        .find_map(|taking_line: &TakingLine<'_>| {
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

    /// Where a work item is that carries these labels since its creation.
    fn position_with_labels(
        floor_configuration: &FloorConfiguration,
        labels: &[&str],
    ) -> WorkItemPosition {
        work_item_position(floor_configuration, &any_work_item().labelled(labels), &[])
    }

    /// The position at the step, of a work item that carries its label since its creation and that of no other step.
    fn at_step_since_creation(step_address: StepAddress) -> WorkItemPosition {
        WorkItemPosition::AtStep {
            step_address,
            entered_at: any_work_item().created_at,
            several_steps: false,
        }
    }

    /// The position in the storage of the line, of a work item that carries its label since its creation.
    fn stored_since_creation(
        floor_configuration: &FloorConfiguration,
        line_key: &str,
    ) -> WorkItemPosition {
        WorkItemPosition::InStorage {
            line_index: line_in(floor_configuration, line_key).line_index,
            entered_at: any_work_item().created_at,
        }
    }

    /// `spec` (step `spec::draft`, exit `spec::no-dev`) feeds `dev` (storage `dev::backlog`, steps `dev::doing` and
    /// `dev::review`).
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

    /// The position in the only exit of `spec`, in the configurations that have one.
    fn in_exit_of_spec(floor_configuration: &FloorConfiguration) -> WorkItemPosition {
        let spec_configured_line: ConfiguredLine<'_> = line_in(floor_configuration, "spec");
        WorkItemPosition::InExit {
            line_index: spec_configured_line.line_index,
            exit_index: spec_configured_line.exit_index("spec::no-dev"),
        }
    }

    #[test]
    fn a_work_item_with_one_step_label_is_at_that_step() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        assert_eq!(
            position_with_labels(&floor_configuration, &["dev::review", "unrelated"]),
            at_step_since_creation(
                line_in(&floor_configuration, "dev").step_address("dev::review")
            )
        );
    }

    #[test]
    fn an_exit_label_wins_over_a_step_label() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        assert_eq!(
            position_with_labels(&floor_configuration, &["spec::no-dev", "spec::draft"]),
            in_exit_of_spec(&floor_configuration)
        );
    }

    #[test]
    fn a_work_item_with_no_label_of_a_line_is_off_the_floor() {
        assert_eq!(
            position_with_labels(
                &spec_and_two_step_dev_floor_configuration(),
                &["unrelated", "priority::high"]
            ),
            WorkItemPosition::OffFloor
        );
    }

    #[test]
    fn a_work_item_with_the_storage_label_alone_is_stored_since_the_label_was_added() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        let work_item: WorkItem = any_work_item().labelled(&["dev::backlog"]);
        let label_change_into_storage: LabelChange =
            added(work_item.id, "dev::backlog", december(9));
        assert_eq!(
            work_item_position(
                &floor_configuration,
                &work_item,
                &[&label_change_into_storage]
            ),
            WorkItemPosition::InStorage {
                line_index: line_in(&floor_configuration, "dev").line_index,
                entered_at: december(9)
            }
        );
    }

    #[test]
    fn a_step_label_wins_over_the_storage_label() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        assert_eq!(
            position_with_labels(&floor_configuration, &["dev::backlog", "spec::draft"]),
            at_step_since_creation(
                line_in(&floor_configuration, "spec").step_address("spec::draft")
            )
        );
    }

    #[test]
    fn an_exit_label_wins_over_the_storage_label() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        assert_eq!(
            position_with_labels(&floor_configuration, &["dev::backlog", "spec::no-dev"]),
            in_exit_of_spec(&floor_configuration)
        );
    }

    #[test]
    fn two_step_labels_place_the_work_item_at_the_most_recent() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        let work_item: WorkItem = any_work_item().labelled(&["spec::draft", "dev::doing"]);
        let label_change_into_doing: LabelChange = added(work_item.id, "dev::doing", december(8));
        let label_change_into_draft: LabelChange = added(work_item.id, "spec::draft", december(9));
        assert_eq!(
            work_item_position(
                &floor_configuration,
                &work_item,
                &[&label_change_into_draft, &label_change_into_doing]
            ),
            WorkItemPosition::AtStep {
                step_address: line_in(&floor_configuration, "spec").step_address("spec::draft"),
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
        let floor_configuration: FloorConfiguration =
            floor_configuration_with_a_line_without_category();
        assert_eq!(
            position_with_labels(&floor_configuration, &["cat::dev", "dev::doing"]),
            at_step_since_creation(line_in(&floor_configuration, "dev").step_address("dev::doing"))
        );
    }

    #[test]
    fn on_a_line_with_a_category_the_step_label_alone_does_not_place_the_work_item() {
        assert_eq!(
            position_with_labels(
                &floor_configuration_with_a_line_without_category(),
                &["dev::doing"]
            ),
            WorkItemPosition::OffFloor
        );
    }

    #[test]
    fn on_a_line_with_a_category_the_storage_label_and_the_category_store_the_work_item() {
        let floor_configuration: FloorConfiguration =
            floor_configuration_with_a_line_without_category();
        assert_eq!(
            position_with_labels(&floor_configuration, &["cat::dev", "dev::backlog"]),
            stored_since_creation(&floor_configuration, "dev")
        );
    }

    #[test]
    fn on_a_line_with_a_category_the_storage_label_alone_does_not_store_the_work_item() {
        assert_eq!(
            position_with_labels(
                &floor_configuration_with_a_line_without_category(),
                &["dev::backlog"]
            ),
            WorkItemPosition::OffFloor
        );
    }

    #[test]
    fn on_a_line_with_a_category_the_exit_label_and_the_category_count_in_the_exit() {
        let floor_configuration: FloorConfiguration =
            floor_configuration_with_a_line_without_category();
        assert_eq!(
            position_with_labels(&floor_configuration, &["cat::spec", "spec::no-dev"]),
            in_exit_of_spec(&floor_configuration)
        );
    }

    #[test]
    fn on_a_line_with_a_category_the_exit_label_alone_does_not_count_in_the_exit() {
        assert_eq!(
            position_with_labels(
                &floor_configuration_with_a_line_without_category(),
                &["spec::no-dev"]
            ),
            WorkItemPosition::OffFloor
        );
    }

    #[test]
    fn on_a_line_without_a_category_the_step_label_alone_places_the_work_item() {
        let floor_configuration: FloorConfiguration =
            floor_configuration_with_a_line_without_category();
        assert_eq!(
            position_with_labels(&floor_configuration, &["split::todo"]),
            at_step_since_creation(
                line_in(&floor_configuration, "split").step_address("split::todo")
            )
        );
    }

    #[test]
    fn a_step_label_without_its_category_does_not_count_as_a_second_step() {
        let floor_configuration: FloorConfiguration =
            floor_configuration_with_a_line_without_category();
        // The category of spec and a step of each line: only the step of spec places the item.
        let work_item: WorkItem =
            any_work_item().labelled(&["cat::spec", "spec::draft", "dev::doing"]);
        let label_change_into_doing: LabelChange = added(work_item.id, "dev::doing", december(9));
        assert_eq!(
            work_item_position(
                &floor_configuration,
                &work_item,
                &[&label_change_into_doing]
            ),
            at_step_since_creation(
                line_in(&floor_configuration, "spec").step_address("spec::draft")
            )
        );
    }

    #[test]
    fn a_work_item_that_is_only_a_bug_is_on_the_bugs_line() {
        let floor_configuration: FloorConfiguration = bugs_dev_and_support_floor_configuration();
        assert_eq!(
            position_with_labels(&floor_configuration, &["kind::bug", "bug::new"]),
            stored_since_creation(&floor_configuration, "bugs")
        );
    }

    #[test]
    fn a_bug_carrying_the_category_of_another_line_is_not_on_the_bugs_line() {
        // A development ticket that is also a bug: its `bug::new` label does not store it with the bugs.
        assert_eq!(
            position_with_labels(
                &bugs_dev_and_support_floor_configuration(),
                &["kind::bug", "cat::dev", "bug::new"]
            ),
            WorkItemPosition::OffFloor
        );
    }

    #[test]
    fn a_bug_carrying_the_category_of_another_line_is_at_its_step_on_that_line() {
        let floor_configuration: FloorConfiguration = bugs_dev_and_support_floor_configuration();
        assert_eq!(
            position_with_labels(
                &floor_configuration,
                &["kind::bug", "cat::dev", "dev::doing"]
            ),
            at_step_since_creation(line_in(&floor_configuration, "dev").step_address("dev::doing"))
        );
    }

    // dev and support share the step label `dev::go-prod`.

    #[test]
    fn a_support_request_at_the_step_shared_with_dev_is_on_the_support_line() {
        let floor_configuration: FloorConfiguration = bugs_dev_and_support_floor_configuration();
        // It waits for the release that fixes it.
        assert_eq!(
            position_with_labels(&floor_configuration, &["cat::support", "dev::go-prod"]),
            at_step_since_creation(
                line_in(&floor_configuration, "support").step_address("dev::go-prod")
            )
        );
    }

    #[test]
    fn a_development_at_the_step_shared_with_support_is_on_the_dev_line() {
        let floor_configuration: FloorConfiguration = bugs_dev_and_support_floor_configuration();
        assert_eq!(
            position_with_labels(&floor_configuration, &["cat::dev", "dev::go-prod"]),
            at_step_since_creation(
                line_in(&floor_configuration, "dev").step_address("dev::go-prod")
            )
        );
    }

    #[test]
    fn a_work_item_of_both_categories_at_a_shared_step_is_on_the_first_line_in_file_order() {
        let floor_configuration: FloorConfiguration = bugs_dev_and_support_floor_configuration();
        assert_eq!(
            position_with_labels(
                &floor_configuration,
                &["cat::support", "cat::dev", "dev::go-prod"]
            ),
            at_step_since_creation(
                line_in(&floor_configuration, "dev").step_address("dev::go-prod")
            )
        );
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

    /// The position in the parked tank of that label.
    fn parked_in_tank(configured_line: ConfiguredLine, parked_label: &str) -> WorkItemPosition {
        WorkItemPosition::Parked {
            line_index: configured_line.line_index,
            parked_tank_index: configured_line.parked_tank_index(parked_label),
        }
    }

    #[test]
    fn a_work_item_with_the_category_and_the_parked_label_of_a_line_is_parked_on_it() {
        let floor_configuration: FloorConfiguration = floor_configuration_with_three_parked_tanks();
        assert_eq!(
            position_with_labels(&floor_configuration, &["cat::dev", "dev::stale"]),
            parked_in_tank(line_in(&floor_configuration, "dev"), "dev::stale")
        );
    }

    #[test]
    fn the_parked_label_wins_over_a_step_label_of_the_line() {
        let floor_configuration: FloorConfiguration = floor_configuration_with_three_parked_tanks();
        assert_eq!(
            position_with_labels(
                &floor_configuration,
                &["cat::dev", "dev::stale", "dev::doing"]
            ),
            parked_in_tank(line_in(&floor_configuration, "dev"), "dev::stale")
        );
    }

    #[test]
    fn the_parked_label_wins_over_the_storage_label_of_the_line() {
        let floor_configuration: FloorConfiguration = floor_configuration_with_three_parked_tanks();
        assert_eq!(
            position_with_labels(
                &floor_configuration,
                &["cat::dev", "dev::stale", "dev::backlog"]
            ),
            parked_in_tank(line_in(&floor_configuration, "dev"), "dev::stale")
        );
    }

    #[test]
    fn a_work_item_with_the_label_of_the_second_tank_of_a_line_is_parked_in_that_tank() {
        let floor_configuration: FloorConfiguration = floor_configuration_with_three_parked_tanks();
        assert_eq!(
            position_with_labels(&floor_configuration, &["cat::dev", "waiting::client"]),
            parked_in_tank(line_in(&floor_configuration, "dev"), "waiting::client")
        );
    }

    #[test]
    fn a_work_item_with_the_labels_of_two_tanks_of_a_line_is_parked_in_the_first() {
        let floor_configuration: FloorConfiguration = floor_configuration_with_three_parked_tanks();
        assert_eq!(
            position_with_labels(
                &floor_configuration,
                &["waiting::client", "cat::dev", "dev::stale"]
            ),
            parked_in_tank(line_in(&floor_configuration, "dev"), "dev::stale")
        );
    }

    #[test]
    fn the_parked_label_without_the_category_of_the_line_parks_nothing() {
        assert_eq!(
            position_with_labels(
                &floor_configuration_with_three_parked_tanks(),
                &["dev::stale"]
            ),
            WorkItemPosition::OffFloor
        );
    }

    #[test]
    fn a_line_naming_no_category_parks_on_its_parked_label_alone() {
        let floor_configuration: FloorConfiguration = floor_configuration_with_three_parked_tanks();
        assert_eq!(
            position_with_labels(&floor_configuration, &["ops::later"]),
            parked_in_tank(line_in(&floor_configuration, "ops"), "ops::later")
        );
    }

    // The three support belts share the category `cat::support`, the storage and the step.

    fn support_request_of_haropa(step_storage_or_parked_label: &str) -> WorkItem {
        any_work_item().labelled(&["cat::support", step_storage_or_parked_label, "Haropa"])
    }

    fn support_request_of_nobody(step_storage_or_parked_label: &str) -> WorkItem {
        any_work_item().labelled(&["cat::support", step_storage_or_parked_label])
    }

    /// The key of the belt that parks the work item, when all three park `support::stale`.
    fn belt_parking(work_item: &WorkItem) -> Option<String> {
        let mut floor_configuration: FloorConfiguration = support_belts_floor_configuration();
        for line_key in ["haropa-email", "haropa", "support"] {
            floor_configuration = floor_configuration.changing_line(line_key, |line: Line| {
                line.with_parked_tank("support::stale")
            });
        }
        match work_item_position(&floor_configuration, work_item, &[]) {
            WorkItemPosition::Parked { line_index, .. } => {
                line_key_at(&floor_configuration, Some(line_index)).map(str::to_string)
            }
            _ => None,
        }
    }

    #[test]
    fn a_work_item_of_a_client_is_parked_on_the_belt_of_that_client() {
        assert_eq!(
            belt_parking(&support_request_of_haropa("support::stale")),
            Some("haropa".to_string())
        );
    }

    #[test]
    fn a_work_item_of_a_client_created_by_email_is_parked_on_the_email_belt() {
        assert_eq!(
            belt_parking(&support_request_of_haropa("support::stale").created_by_email()),
            Some("haropa-email".to_string())
        );
    }

    #[test]
    fn a_work_item_of_no_listed_client_is_parked_on_the_shared_belt() {
        assert_eq!(
            belt_parking(&support_request_of_nobody("support::stale")),
            Some("support".to_string())
        );
    }

    /// The key of the belt with the work item at its step.
    fn belt_working_on(work_item: &WorkItem) -> Option<String> {
        let floor_configuration: FloorConfiguration = support_belts_floor_configuration();
        match work_item_position(&floor_configuration, work_item, &[]) {
            WorkItemPosition::AtStep {
                step_address,
                // One line only takes the item, although three carry the label.
                several_steps: false,
                ..
            } => {
                line_key_at(&floor_configuration, Some(step_address.line_index)).map(str::to_string)
            }
            _ => None,
        }
    }

    #[test]
    fn a_work_item_of_a_client_is_on_the_belt_of_that_client() {
        assert_eq!(
            belt_working_on(&support_request_of_haropa("support::doing")),
            Some("haropa".to_string())
        );
    }

    #[test]
    fn a_work_item_in_a_project_of_a_client_is_on_the_belt_of_that_client() {
        assert_eq!(
            belt_working_on(
                &support_request_of_nobody("support::doing")
                    .in_project("acme/clients/haropa/support")
            ),
            Some("haropa".to_string())
        );
    }

    #[test]
    fn a_work_item_of_a_client_created_by_email_is_on_the_email_belt() {
        assert_eq!(
            belt_working_on(&support_request_of_haropa("support::doing").created_by_email()),
            Some("haropa-email".to_string())
        );
    }

    #[test]
    fn a_work_item_of_no_listed_client_is_on_the_shared_belt_by_email_or_not() {
        let work_item_of_nobody: WorkItem = support_request_of_nobody("support::doing");
        assert_eq!(
            belt_working_on(&work_item_of_nobody),
            Some("support".to_string())
        );
        assert_eq!(
            belt_working_on(&work_item_of_nobody.created_by_email()),
            Some("support".to_string())
        );
    }

    /// The key of the belt with the work item in its storage.
    fn belt_storing(work_item: &WorkItem) -> Option<String> {
        let floor_configuration: FloorConfiguration = support_belts_floor_configuration();
        match work_item_position(&floor_configuration, work_item, &[]) {
            WorkItemPosition::InStorage { line_index, .. } => {
                line_key_at(&floor_configuration, Some(line_index)).map(str::to_string)
            }
            _ => None,
        }
    }

    #[test]
    fn a_work_item_of_a_client_is_stored_on_the_belt_of_that_client() {
        assert_eq!(
            belt_storing(&support_request_of_haropa("support::new")),
            Some("haropa".to_string())
        );
    }

    #[test]
    fn a_work_item_of_a_client_created_by_email_is_stored_on_the_email_belt() {
        assert_eq!(
            belt_storing(&support_request_of_haropa("support::new").created_by_email()),
            Some("haropa-email".to_string())
        );
    }

    #[test]
    fn a_work_item_of_no_listed_client_is_stored_on_the_shared_belt() {
        assert_eq!(
            belt_storing(&support_request_of_nobody("support::new")),
            Some("support".to_string())
        );
    }
}
