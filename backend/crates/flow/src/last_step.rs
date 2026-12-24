//! The step a work item was at most recently.

use factory_domain::factory::Factory;
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::work_item::WorkItem;

use crate::label_added_at::label_added_at;
use crate::line_taking_work_item::{
    carries_another_category, category_takes, first_taking_lines, restriction_takes, steps_of,
};
use crate::step_address::StepAddress;

/// The step an item was at most recently, judged from its current labels and from every step label ever added to it.
pub fn last_step(
    factory: &Factory,
    work_item: &WorkItem,
    label_changes: &[&LabelChange],
) -> Option<StepAddress> {
    let taking_lines = first_taking_lines(factory, |line| {
        // The category may have been removed since; an item carrying the category of another line was never on this one.
        let takes_by_category =
            category_takes(line, work_item) || !carries_another_category(factory, line, work_item);
        restriction_takes(factory, line, work_item) && takes_by_category
    });
    let was_ever_carried = |label: &String| {
        work_item.labels.contains(label)
            || label_changes.iter().any(|label_change| {
                label_change.action == LabelAction::Added && &label_change.label == label
            })
    };
    steps_of(&taking_lines)
        .filter(|(_, step)| was_ever_carried(&step.label))
        .max_by_key(|(_, step)| label_added_at(work_item, &step.label, label_changes))
        .map(|(step_address, _)| step_address)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        added, category_first, december, ends, factory, feeds, line, step, with_exit, with_storage,
        work_item,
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
    fn last_step_uses_history_when_labels_were_removed() {
        let work_item = work_item(1, &[]);
        let doing = added(1, "dev::doing", december(8));
        let review = added(1, "dev::review", december(9));
        assert_eq!(
            last_step(&two_lines(), &work_item, &[&review, &doing]),
            Some(StepAddress {
                line_index: 1,
                step_index: 1
            })
        );
        assert_eq!(last_step(&two_lines(), &work_item, &[]), None);
    }

    #[test]
    fn the_last_step_of_a_closed_item_is_on_the_line_of_its_category_among_lines_sharing_a_label() {
        // dev and support share `dev::go-prod`: a closed support request still ended on the support line.
        let mut resolved = work_item(1, &["cat::support"]);
        resolved.state = "closed".to_string();
        let doing = added(1, "support::doing", december(8));
        let go_prod = added(1, "dev::go-prod", december(9));
        assert_eq!(
            last_step(&category_first(), &resolved, &[&doing]),
            Some(StepAddress {
                line_index: 2,
                step_index: 0
            })
        );
        assert_eq!(
            last_step(&category_first(), &resolved, &[&doing, &go_prod]),
            Some(StepAddress {
                line_index: 2,
                step_index: 1
            })
        );
        let mut released = work_item(2, &["cat::dev"]);
        released.state = "closed".to_string();
        let released_go_prod = added(2, "dev::go-prod", december(9));
        assert_eq!(
            last_step(&category_first(), &released, &[&released_go_prod]),
            Some(StepAddress {
                line_index: 1,
                step_index: 1
            })
        );
    }
}
