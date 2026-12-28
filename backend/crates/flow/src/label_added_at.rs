//! When a work item came where a label places it: the last time the label was added, else its creation.

use chrono::{DateTime, Utc};
use factory_domain::aggregates::synced_work_item::label_change::{LabelAction, LabelChange};
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::label::Label;

/// `label_changes` are those of this work item, in any order.
pub fn label_added_at(
    work_item: &WorkItem,
    label: &Label,
    label_changes: &[&LabelChange],
) -> DateTime<Utc> {
    label_changes
        .iter()
        .filter(|label_change: &&&LabelChange| {
            label_change.action == LabelAction::Added && &label_change.label == label
        })
        .map(|label_change: &&LabelChange| label_change.changed_at)
        .max()
        .unwrap_or(work_item.created_at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    /// When the label `dev::doing` was added to the work item.
    fn doing_added_at(work_item: &WorkItem, label_changes: &[&LabelChange]) -> DateTime<Utc> {
        label_added_at(work_item, &Label::from("dev::doing"), label_changes)
    }

    #[test]
    fn without_history_the_label_dates_from_the_creation() {
        let work_item: WorkItem = any_work_item().labelled(&["dev::doing"]);
        assert_eq!(doing_added_at(&work_item, &[]), work_item.created_at);
    }

    #[test]
    fn a_label_added_twice_dates_from_the_last_time() {
        let work_item: WorkItem = any_work_item().labelled(&["dev::doing"]);
        let first_label_change: LabelChange = added(work_item.id, "dev::doing", december(8));
        let last_label_change: LabelChange = added(work_item.id, "dev::doing", december(11));
        assert_eq!(
            doing_added_at(&work_item, &[&last_label_change, &first_label_change]),
            december(11)
        );
    }

    #[test]
    fn the_removal_of_a_label_does_not_change_when_it_was_added() {
        let work_item: WorkItem = any_work_item();
        let label_change_adding_doing: LabelChange = added(work_item.id, "dev::doing", december(8));
        let label_change_removing_doing: LabelChange = LabelChange {
            action: LabelAction::Removed,
            ..added(work_item.id, "dev::doing", december(9))
        };
        assert_eq!(
            doing_added_at(
                &work_item,
                &[&label_change_adding_doing, &label_change_removing_doing]
            ),
            december(8)
        );
    }

    #[test]
    fn another_label_added_later_does_not_change_when_a_label_was_added() {
        let work_item: WorkItem = any_work_item().labelled(&["dev::doing", "dev::review"]);
        let label_change_adding_doing: LabelChange = added(work_item.id, "dev::doing", december(8));
        let label_change_adding_review: LabelChange =
            added(work_item.id, "dev::review", december(10));
        assert_eq!(
            doing_added_at(
                &work_item,
                &[&label_change_adding_doing, &label_change_adding_review]
            ),
            december(8)
        );
    }

    #[test]
    fn with_a_history_of_other_labels_only_the_label_dates_from_the_creation() {
        let work_item: WorkItem = any_work_item().labelled(&["dev::doing"]);
        let label_change_adding_review: LabelChange =
            added(work_item.id, "dev::review", december(10));
        assert_eq!(
            doing_added_at(&work_item, &[&label_change_adding_review]),
            work_item.created_at
        );
    }
}
