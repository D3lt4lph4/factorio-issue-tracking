//! The step a work item was at most recently.

use crate::line_taking_work_item::TakingLine;
use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::label::Label;
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::line::Line;
use factory_domain::step::Step;
use factory_domain::work_item::WorkItem;

use crate::label_added_at::label_added_at;
use crate::line_taking_work_item::{
    carries_another_category, category_takes, first_taking_lines, restriction_takes, steps_of,
};
use crate::step_address::StepAddress;

/// The step an item was at most recently, judged from its current labels and from every step label ever added to it.
pub fn last_step(
    floor_configuration: &FloorConfiguration,
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> Option<StepAddress> {
    let taking_lines: Vec<TakingLine<'_>> =
        first_taking_lines(floor_configuration, |line: &Line| {
            // The category may have been removed since; an item carrying the category of another line was never on this one.
            let takes_by_category: bool = category_takes(line, work_item)
                || !carries_another_category(floor_configuration, line, work_item);
            restriction_takes(floor_configuration, line, work_item) && takes_by_category
        });
    let was_ever_carried = |label: &Label| {
        work_item.labels.contains(label)
            || label_changes.iter().any(|label_change: &&LabelChange| {
                label_change.action == LabelAction::Added && &label_change.label == label
            })
    };
    steps_of(&taking_lines)
        .filter(|(_, step): &(StepAddress, &Step)| was_ever_carried(&step.label))
        .max_by_key(|(_, step): &(StepAddress, &Step)| {
            label_added_at(work_item, &step.label, label_changes)
        })
        .map(|(step_address, _): (StepAddress, &Step)| step_address)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    /// `spec` (step `spec::draft`) feeds `dev` (steps `dev::doing` and `dev::review`).
    fn spec_and_two_step_dev_floor_configuration() -> FloorConfiguration {
        floor_configuration(vec![
            line("spec").with_step(step("spec::draft")).feeding("dev"),
            line("dev")
                .with_step(step("dev::doing"))
                .with_step(step("dev::review")),
        ])
    }

    #[test]
    fn a_closed_work_item_without_labels_was_last_at_the_step_added_last() {
        let floor_configuration: FloorConfiguration = spec_and_two_step_dev_floor_configuration();
        let work_item: WorkItem = any_work_item().closed_on(december(10));
        let label_change_into_doing: LabelChange = added(work_item.id, "dev::doing", december(8));
        let label_change_into_review: LabelChange = added(work_item.id, "dev::review", december(9));
        assert_eq!(
            last_step(
                &floor_configuration,
                &work_item,
                &[&label_change_into_review, &label_change_into_doing]
            ),
            Some(line_in(&floor_configuration, "dev").step_address("dev::review"))
        );
    }

    #[test]
    fn a_closed_work_item_without_labels_nor_history_was_at_no_step() {
        let work_item: WorkItem = any_work_item().closed_on(december(10));
        assert_eq!(
            last_step(
                &spec_and_two_step_dev_floor_configuration(),
                &work_item,
                &[]
            ),
            None
        );
    }

    // dev and support share the step label `dev::go-prod`.

    #[test]
    fn a_closed_support_request_was_last_at_a_step_of_the_support_line() {
        let floor_configuration: FloorConfiguration = bugs_dev_and_support_floor_configuration();
        let support_work_item: WorkItem = any_work_item()
            .labelled(&["cat::support"])
            .closed_on(december(10));
        let label_change_into_doing: LabelChange =
            added(support_work_item.id, "support::doing", december(8));
        assert_eq!(
            last_step(
                &floor_configuration,
                &support_work_item,
                &[&label_change_into_doing]
            ),
            Some(line_in(&floor_configuration, "support").step_address("support::doing"))
        );
    }

    #[test]
    fn a_closed_support_request_was_last_at_the_shared_step_of_the_support_line() {
        let floor_configuration: FloorConfiguration = bugs_dev_and_support_floor_configuration();
        let support_work_item: WorkItem = any_work_item()
            .labelled(&["cat::support"])
            .closed_on(december(10));
        let label_change_into_doing: LabelChange =
            added(support_work_item.id, "support::doing", december(8));
        let label_change_into_go_prod: LabelChange =
            added(support_work_item.id, "dev::go-prod", december(9));
        assert_eq!(
            last_step(
                &floor_configuration,
                &support_work_item,
                &[&label_change_into_doing, &label_change_into_go_prod]
            ),
            Some(line_in(&floor_configuration, "support").step_address("dev::go-prod"))
        );
    }

    #[test]
    fn a_closed_development_was_last_at_the_shared_step_of_the_dev_line() {
        let floor_configuration: FloorConfiguration = bugs_dev_and_support_floor_configuration();
        let dev_work_item: WorkItem = any_work_item()
            .labelled(&["cat::dev"])
            .closed_on(december(10));
        let label_change_into_go_prod: LabelChange =
            added(dev_work_item.id, "dev::go-prod", december(9));
        assert_eq!(
            last_step(
                &floor_configuration,
                &dev_work_item,
                &[&label_change_into_go_prod]
            ),
            Some(line_in(&floor_configuration, "dev").step_address("dev::go-prod"))
        );
    }
}
