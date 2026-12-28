//! The one line that holds a work item, or why there is none: its main label says which lines may hold it, and their
//! restrictions which one does.

use crate::aggregates::floor_configuration::client::Client;
use crate::aggregates::floor_configuration::line_only::LineOnly;
use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::floor_plan::FloorConfiguration;
use crate::computed::floor_plan::line_plan::Line;
use crate::label::Label;

use crate::computed::line_of_work_item::chosen_main_label::chosen_main_label;
use crate::computed::line_of_work_item::no_line_reason::NoLineReason;
use crate::computed::place_of_work_item::client_of::client_of;

/// The line that holds a work item, with its index in the order of the configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoldingLine<'a> {
    pub line_index: usize,
    pub line: &'a Line,
}

pub fn line_holding_work_item<'a>(
    floor_configuration: &'a FloorConfiguration,
    work_item: &WorkItem,
) -> Result<HoldingLine<'a>, NoLineReason> {
    let main_label: &Label = chosen_main_label(floor_configuration, work_item)?;
    line_of_main_label_taking(floor_configuration, main_label, work_item)
}

/// Among the lines of the main label, the one whose restriction takes the work item, or else the one without a
/// restriction.
pub fn line_of_main_label_taking<'a>(
    floor_configuration: &'a FloorConfiguration,
    main_label: &Label,
    work_item: &WorkItem,
) -> Result<HoldingLine<'a>, NoLineReason> {
    let client: Option<&Client> = client_of(&floor_configuration.clients, work_item);
    let lines_of_main_label: Vec<HoldingLine> = floor_configuration
        .lines
        .iter()
        .enumerate()
        .filter(|(_, line): &(usize, &Line)| &line.main_label == main_label)
        .map(|(line_index, line): (usize, &'a Line)| HoldingLine { line_index, line })
        .collect();
    let restricted_line_taking_it: Option<&HoldingLine> =
        lines_of_main_label
            .iter()
            .find(|line_of_main_label: &&HoldingLine| {
                line_of_main_label
                    .line
                    .only
                    .as_ref()
                    .is_some_and(|line_only: &LineOnly| {
                        restriction_takes(line_only, client, work_item)
                    })
            });
    let unrestricted_line: Option<&HoldingLine> = lines_of_main_label
        .iter()
        .find(|line_of_main_label: &&HoldingLine| line_of_main_label.line.only.is_none());
    restricted_line_taking_it
        .or(unrestricted_line)
        .copied()
        .ok_or_else(|| NoLineReason::NotTakenByLinesOfMainLabel {
            main_label: main_label.clone(),
        })
}

/// `client` is the one the work item belongs to.
fn restriction_takes(line_only: &LineOnly, client: Option<&Client>, work_item: &WorkItem) -> bool {
    let takes_client: bool = match &line_only.client {
        None => true,
        Some(client_key) => client.is_some_and(|client: &Client| &client.key == client_key),
    };
    let takes_origin: bool = match line_only.by_email {
        None => true,
        Some(created_by_email) => created_by_email == work_item.created_by_email,
    };
    takes_client && takes_origin
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    fn line_key_holding(
        floor_configuration: &FloorConfiguration,
        work_item: &WorkItem,
    ) -> Result<String, NoLineReason> {
        line_holding_work_item(floor_configuration, work_item)
            .map(|holding_line: HoldingLine| holding_line.line.key.clone())
    }

    /// `support` takes everything and comes before `mails`, only for the work items created by e-mail.
    fn unrestricted_line_before_the_email_line() -> FloorConfiguration {
        floor_configuration(vec![
            line("support").of_main_label("cat::support"),
            line("mails")
                .of_main_label("cat::support")
                .only_for_emails(),
        ])
    }

    #[test]
    fn the_restricted_line_that_takes_a_work_item_holds_it_even_after_the_unrestricted_one() {
        let emailed_work_item: WorkItem = any_work_item()
            .labelled(&["cat::support"])
            .created_by_email();
        assert_eq!(
            line_key_holding(
                &unrestricted_line_before_the_email_line(),
                &emailed_work_item
            ),
            Ok("mails".to_string())
        );
    }

    #[test]
    fn the_unrestricted_line_holds_what_no_restricted_line_takes() {
        assert_eq!(
            line_key_holding(
                &unrestricted_line_before_the_email_line(),
                &any_work_item().labelled(&["cat::support"])
            ),
            Ok("support".to_string())
        );
    }

    #[test]
    fn a_work_item_that_no_line_of_its_main_label_takes_is_held_by_none() {
        let floor_configuration: FloorConfiguration = floor_configuration(vec![
            line("mails")
                .of_main_label("cat::support")
                .only_for_emails(),
        ]);
        assert_eq!(
            line_key_holding(
                &floor_configuration,
                &any_work_item().labelled(&["cat::support"])
            ),
            Err(NoLineReason::NotTakenByLinesOfMainLabel {
                main_label: Label::from("cat::support")
            })
        );
    }

    #[test]
    fn a_line_only_for_a_client_does_not_hold_a_work_item_of_nobody() {
        let floor_configuration: FloorConfiguration = support_belts_floor_configuration()
            .changing_line("support", |line: Line| {
                line.of_main_label("cat::everything-else")
            });
        assert_eq!(
            line_key_holding(
                &floor_configuration,
                &any_work_item().labelled(&["cat::support"])
            ),
            Err(NoLineReason::NotTakenByLinesOfMainLabel {
                main_label: Label::from("cat::support")
            })
        );
    }

    #[test]
    fn a_step_label_of_a_line_without_its_main_label_puts_a_work_item_on_no_line() {
        assert_eq!(
            line_key_holding(
                &floor_configuration_with_ore(),
                &any_work_item().labelled(&["dev::doing"])
            ),
            Err(NoLineReason::NoMainLabel)
        );
    }

    #[test]
    fn the_priority_decides_the_line_of_a_work_item_of_two_main_labels() {
        assert_eq!(
            line_key_holding(
                &bugs_dev_and_support_floor_configuration(),
                &any_work_item().labelled(&["kind::bug", "cat::dev"])
            ),
            Ok("dev".to_string())
        );
    }
}
