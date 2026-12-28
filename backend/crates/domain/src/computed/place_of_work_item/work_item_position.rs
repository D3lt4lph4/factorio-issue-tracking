//! Where a work item is: at the step whose label it carries, in an exit, in the storage or in a parked tank of the line that
//! holds it, spilled beside that line, or on no line at all.

use crate::aggregates::synced_work_item::label_change::LabelChange;
use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::floor_plan::FloorConfiguration;
use crate::computed::floor_plan::exit_plan::Exit;
use crate::computed::floor_plan::parked_tank_plan::ParkedTank;
use crate::computed::floor_plan::step_plan::Step;
use crate::computed::floor_plan::storage_plan::Storage;
use chrono::{DateTime, Utc};

use crate::computed::line_of_work_item::line_holding_work_item::{
    HoldingLine, line_holding_work_item,
};
use crate::computed::line_of_work_item::no_line_reason::NoLineReason;
use crate::computed::place_of_work_item::label_added_at::label_added_at;
use crate::computed::place_of_work_item::step_address::StepAddress;

#[derive(Debug, Clone, PartialEq)]
pub enum WorkItemPosition {
    AtStep {
        step_address: StepAddress,
        entered_at: DateTime<Utc>,
        /// The item carries two or more step labels of its line; it is placed at the one it entered last.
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
    /// The line holds the item, which carries none of its step, storage, exit and parked labels.
    Spilled {
        line_index: usize,
    },
    OnNoLine {
        no_line_reason: NoLineReason,
    },
}

/// Only the labels of the line that holds the item count.
pub fn work_item_position(
    floor_configuration: &FloorConfiguration,
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> WorkItemPosition {
    match line_holding_work_item(floor_configuration, work_item) {
        Ok(holding_line) => position_on_line(holding_line, work_item, label_changes),
        Err(no_line_reason) => WorkItemPosition::OnNoLine { no_line_reason },
    }
}

fn position_on_line(
    holding_line: HoldingLine,
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> WorkItemPosition {
    // An item carrying an exit label left its line, whatever else it carries.
    position_in_exit(holding_line, work_item)
        // Set aside, wherever it was.
        .or_else(|| position_in_parked_tank(holding_line, work_item))
        // A step label wins over a storage label: the item has started.
        .or_else(|| position_at_step(holding_line, work_item, label_changes))
        .or_else(|| position_in_storage(holding_line, work_item, label_changes))
        .unwrap_or(WorkItemPosition::Spilled {
            line_index: holding_line.line_index,
        })
}

/// Among the exits of the line, the first in file order whose label the item carries.
fn position_in_exit(holding_line: HoldingLine, work_item: &WorkItem) -> Option<WorkItemPosition> {
    let exit_index: usize = holding_line
        .line
        .exits
        .iter()
        .position(|exit: &Exit| work_item.labels.contains(&exit.label))?;
    Some(WorkItemPosition::InExit {
        line_index: holding_line.line_index,
        exit_index,
    })
}

/// Among the tanks of the line, the first in file order whose label the item carries.
fn position_in_parked_tank(
    holding_line: HoldingLine,
    work_item: &WorkItem,
) -> Option<WorkItemPosition> {
    let parked_tank_index: usize = holding_line
        .line
        .parked_tanks
        .iter()
        .position(|parked_tank: &ParkedTank| work_item.labels.contains(&parked_tank.label))?;
    Some(WorkItemPosition::Parked {
        line_index: holding_line.line_index,
        parked_tank_index,
    })
}

/// Among several step labels, the one added last; on a tie, the later step in file order.
fn position_at_step(
    holding_line: HoldingLine,
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> Option<WorkItemPosition> {
    let steps_carried: Vec<(StepAddress, DateTime<Utc>)> = holding_line
        .line
        .steps
        .iter()
        .enumerate()
        .filter(|(_, step): &(usize, &Step)| work_item.labels.contains(&step.label))
        .map(|(step_index, step): (usize, &Step)| {
            let step_address: StepAddress = StepAddress {
                line_index: holding_line.line_index,
                step_index,
            };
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

fn position_in_storage(
    holding_line: HoldingLine,
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> Option<WorkItemPosition> {
    let storage: &Storage = holding_line.line.storage.as_ref()?;
    if !work_item.labels.contains(&storage.label) {
        return None;
    }
    Some(WorkItemPosition::InStorage {
        line_index: holding_line.line_index,
        entered_at: label_added_at(work_item, &storage.label, label_changes),
    })
}

#[cfg(test)]
mod tests {
    use crate::computed::floor_plan::line_plan::Line;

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

    /// The position of a work item held by the line, carrying none of its step, storage, exit and parked labels.
    fn spilled_beside(
        floor_configuration: &FloorConfiguration,
        line_key: &str,
    ) -> WorkItemPosition {
        WorkItemPosition::Spilled {
            line_index: line_in(floor_configuration, line_key).line_index,
        }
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
    fn a_work_item_with_the_main_label_and_a_step_label_of_a_line_is_at_that_step() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        assert_eq!(
            position_with_labels(&floor_configuration, &["cat::dev", "dev::review"]),
            at_step_since_creation(
                line_in(&floor_configuration, "dev").step_address("dev::review")
            )
        );
    }

    #[test]
    fn a_step_label_without_a_main_label_puts_a_work_item_on_no_line() {
        assert_eq!(
            position_with_labels(
                &spec_and_two_step_dev_floor_configuration(),
                &["dev::review"]
            ),
            WorkItemPosition::OnNoLine {
                no_line_reason: NoLineReason::NoMainLabel
            }
        );
    }

    #[test]
    fn a_work_item_with_the_main_label_of_a_line_and_no_label_of_a_place_on_it_is_spilled_beside_it()
     {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        assert_eq!(
            position_with_labels(&floor_configuration, &["cat::dev", "unrelated"]),
            spilled_beside(&floor_configuration, "dev")
        );
    }

    #[test]
    fn a_step_label_of_another_line_does_not_place_a_work_item_on_the_line_that_holds_it() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        assert_eq!(
            position_with_labels(&floor_configuration, &["cat::spec", "dev::doing"]),
            spilled_beside(&floor_configuration, "spec")
        );
    }

    #[test]
    fn an_exit_label_wins_over_a_step_label() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        assert_eq!(
            position_with_labels(
                &floor_configuration,
                &["cat::spec", "spec::no-dev", "spec::draft"]
            ),
            in_exit_of_spec(&floor_configuration)
        );
    }

    #[test]
    fn a_work_item_with_the_storage_label_is_stored_since_the_label_was_added() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        let work_item: WorkItem = any_work_item().labelled(&["cat::dev", "dev::backlog"]);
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
            position_with_labels(
                &floor_configuration,
                &["cat::dev", "dev::backlog", "dev::doing"]
            ),
            at_step_since_creation(line_in(&floor_configuration, "dev").step_address("dev::doing"))
        );
    }

    #[test]
    fn an_exit_label_wins_over_the_storage_label() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration()
            .changing_line("spec", |line: Line| line.with_storage("spec::backlog"));
        assert_eq!(
            position_with_labels(
                &floor_configuration,
                &["cat::spec", "spec::backlog", "spec::no-dev"]
            ),
            in_exit_of_spec(&floor_configuration)
        );
    }

    #[test]
    fn two_step_labels_of_a_line_place_the_work_item_at_the_most_recent() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        let work_item: WorkItem =
            any_work_item().labelled(&["cat::dev", "dev::doing", "dev::review"]);
        let label_change_into_review: LabelChange = added(work_item.id, "dev::review", december(8));
        let label_change_into_doing: LabelChange = added(work_item.id, "dev::doing", december(9));
        assert_eq!(
            work_item_position(
                &floor_configuration,
                &work_item,
                &[&label_change_into_doing, &label_change_into_review]
            ),
            WorkItemPosition::AtStep {
                step_address: line_in(&floor_configuration, "dev").step_address("dev::doing"),
                entered_at: december(9),
                several_steps: true,
            }
        );
    }

    #[test]
    fn a_step_label_of_another_line_does_not_count_as_a_second_step() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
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
    fn a_bug_that_is_also_a_development_is_spilled_beside_the_dev_line_when_it_is_at_no_step_of_it()
    {
        // Its `bug::new` label does not store it with the bugs: `cat::dev` wins over `kind::bug`.
        let floor_configuration: FloorConfiguration = bugs_dev_and_support_floor_configuration();
        assert_eq!(
            position_with_labels(&floor_configuration, &["kind::bug", "cat::dev", "bug::new"]),
            spilled_beside(&floor_configuration, "dev")
        );
    }

    #[test]
    fn a_bug_that_is_also_a_development_is_at_its_step_on_the_dev_line() {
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
    fn a_work_item_of_two_main_labels_at_a_shared_step_is_on_the_line_the_priority_puts_first() {
        let floor_configuration: FloorConfiguration = bugs_dev_and_support_floor_configuration()
            .with_main_label_priority(&["cat::support", "cat::dev"]);
        assert_eq!(
            position_with_labels(
                &floor_configuration,
                &["cat::support", "cat::dev", "dev::go-prod"]
            ),
            at_step_since_creation(
                line_in(&floor_configuration, "support").step_address("dev::go-prod")
            )
        );
    }

    /// dev parks `dev::stale`, then `waiting::client`; ops parks `ops::later`.
    fn floor_configuration_with_three_parked_tanks() -> FloorConfiguration {
        floor_configuration(vec![
            line("dev")
                .with_step(step("dev::doing"))
                .with_storage("dev::backlog")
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
    fn a_work_item_with_the_main_label_and_the_parked_label_of_a_line_is_parked_on_it() {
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

    // The three support belts share the main label `cat::support`, the storage and the step.

    fn support_request_of_haropa(step_storage_or_parked_label: &str) -> WorkItem {
        any_work_item().labelled(&["cat::support", step_storage_or_parked_label, "Haropa"])
    }

    fn support_request_of_nobody(step_storage_or_parked_label: &str) -> WorkItem {
        any_work_item().labelled(&["cat::support", step_storage_or_parked_label])
    }

    /// The key of the belt that parks the work item, when all three park `support::stale`.
    fn belt_key_parking(work_item: &WorkItem) -> Option<String> {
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
            belt_key_parking(&support_request_of_haropa("support::stale")),
            Some("haropa".to_string())
        );
    }

    #[test]
    fn a_work_item_of_a_client_created_by_email_is_parked_on_the_email_belt() {
        assert_eq!(
            belt_key_parking(&support_request_of_haropa("support::stale").created_by_email()),
            Some("haropa-email".to_string())
        );
    }

    #[test]
    fn a_work_item_of_no_listed_client_is_parked_on_the_shared_belt() {
        assert_eq!(
            belt_key_parking(&support_request_of_nobody("support::stale")),
            Some("support".to_string())
        );
    }

    /// The key of the belt with the work item at its step.
    fn belt_key_working_on(work_item: &WorkItem) -> Option<String> {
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
            belt_key_working_on(&support_request_of_haropa("support::doing")),
            Some("haropa".to_string())
        );
    }

    #[test]
    fn a_work_item_in_a_project_of_a_client_is_on_the_belt_of_that_client() {
        assert_eq!(
            belt_key_working_on(
                &support_request_of_nobody("support::doing")
                    .in_project("acme/clients/haropa/support")
            ),
            Some("haropa".to_string())
        );
    }

    #[test]
    fn a_work_item_of_a_client_created_by_email_is_on_the_email_belt() {
        assert_eq!(
            belt_key_working_on(&support_request_of_haropa("support::doing").created_by_email()),
            Some("haropa-email".to_string())
        );
    }

    #[test]
    fn a_work_item_of_no_listed_client_is_on_the_shared_belt_by_email_or_not() {
        let work_item_of_nobody: WorkItem = support_request_of_nobody("support::doing");
        assert_eq!(
            belt_key_working_on(&work_item_of_nobody),
            Some("support".to_string())
        );
        assert_eq!(
            belt_key_working_on(&work_item_of_nobody.created_by_email()),
            Some("support".to_string())
        );
    }

    /// The key of the belt with the work item in its storage.
    fn belt_key_storing(work_item: &WorkItem) -> Option<String> {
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
            belt_key_storing(&support_request_of_haropa("support::new")),
            Some("haropa".to_string())
        );
    }

    #[test]
    fn a_work_item_of_a_client_created_by_email_is_stored_on_the_email_belt() {
        assert_eq!(
            belt_key_storing(&support_request_of_haropa("support::new").created_by_email()),
            Some("haropa-email".to_string())
        );
    }

    #[test]
    fn a_work_item_of_no_listed_client_is_stored_on_the_shared_belt() {
        assert_eq!(
            belt_key_storing(&support_request_of_nobody("support::new")),
            Some("support".to_string())
        );
    }

    /// The key of the belt beside which the work item is spilled.
    fn belt_key_spilling(work_item: &WorkItem) -> Option<String> {
        let floor_configuration: FloorConfiguration = support_belts_floor_configuration();
        match work_item_position(&floor_configuration, work_item, &[]) {
            WorkItemPosition::Spilled { line_index } => {
                line_key_at(&floor_configuration, Some(line_index)).map(str::to_string)
            }
            _ => None,
        }
    }

    #[test]
    fn a_work_item_of_a_client_is_spilled_beside_the_belt_of_that_client() {
        assert_eq!(
            belt_key_spilling(&any_work_item().labelled(&["cat::support", "Haropa"])),
            Some("haropa".to_string())
        );
    }

    #[test]
    fn a_work_item_of_a_client_created_by_email_is_spilled_beside_the_email_belt() {
        assert_eq!(
            belt_key_spilling(
                &any_work_item()
                    .labelled(&["cat::support", "Haropa"])
                    .created_by_email()
            ),
            Some("haropa-email".to_string())
        );
    }

    #[test]
    fn a_work_item_of_no_listed_client_is_spilled_beside_the_shared_belt() {
        assert_eq!(
            belt_key_spilling(&any_work_item().labelled(&["cat::support"])),
            Some("support".to_string())
        );
    }
}
