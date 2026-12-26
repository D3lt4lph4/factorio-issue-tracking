//! When a work item came where a label places it: the last time the label was added, else its creation.

use chrono::{DateTime, Utc};
use factory_domain::label::Label;
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::work_item::WorkItem;

/// `label_changes` are those of this work item, in any order.
pub fn label_added_at(
    work_item: &WorkItem,
    label: &Label,
    label_changes: &[&LabelChange],
) -> DateTime<Utc> {
    label_changes
        .iter()
        .filter(|label_change| {
            label_change.action == LabelAction::Added && &label_change.label == label
        })
        .map(|label_change| label_change.changed_at)
        .max()
        .unwrap_or(work_item.created_at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    #[test]
    fn without_history_the_label_dates_from_the_creation() {
        let work_item: WorkItem = work_item(1).labelled(&["dev::doing"]);
        assert_eq!(
            label_added_at(&work_item, &Label::from("dev::doing"), &[]),
            work_item.created_at
        );
    }

    #[test]
    fn a_label_added_twice_dates_from_the_last_time() {
        let work_item: WorkItem = work_item(1).labelled(&["dev::doing"]);
        let added_first: LabelChange = added(1, "dev::doing", december(8));
        let removing_label_change: LabelChange = LabelChange {
            action: LabelAction::Removed,
            ..added(1, "dev::doing", december(9))
        };
        let other_label_added: LabelChange = added(1, "dev::review", december(10));
        let added_again: LabelChange = added(1, "dev::doing", december(11));
        let label_changes: [&LabelChange; 4] = [
            &added_again,
            &added_first,
            &other_label_added,
            &removing_label_change,
        ];
        assert_eq!(
            label_added_at(&work_item, &Label::from("dev::doing"), &label_changes),
            december(11)
        );
    }

    #[test]
    fn with_a_history_of_other_labels_only_the_label_dates_from_the_creation() {
        let work_item: WorkItem = work_item(1).labelled(&["dev::doing"]);
        let other_label_added: LabelChange = added(1, "dev::review", december(10));
        assert_eq!(
            label_added_at(
                &work_item,
                &Label::from("dev::doing"),
                &[&other_label_added]
            ),
            work_item.created_at
        );
    }
}
