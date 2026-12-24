//! When a work item came where a label places it: the last time the label was added, else its creation.

use chrono::{DateTime, Utc};
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::work_item::WorkItem;

/// `label_changes` are those of this work item, in any order.
pub fn label_added_at(
    work_item: &WorkItem,
    label: &str,
    label_changes: &[&LabelChange],
) -> DateTime<Utc> {
    label_changes
        .iter()
        .filter(|label_change| {
            label_change.action == LabelAction::Added && label_change.label == label
        })
        .map(|label_change| label_change.changed_at)
        .max()
        .unwrap_or(work_item.created_at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{added, december, work_item};

    #[test]
    fn no_history_means_the_creation_time() {
        let work_item = work_item(1, &["dev::doing"]);
        assert_eq!(
            label_added_at(&work_item, "dev::doing", &[]),
            work_item.created_at
        );
    }

    #[test]
    fn the_last_addition_of_the_label_counts() {
        let work_item = work_item(1, &["dev::doing"]);
        let first = added(1, "dev::doing", december(8));
        let other = added(1, "dev::review", december(10));
        let mut removed = added(1, "dev::doing", december(9));
        removed.action = LabelAction::Removed;
        let again = added(1, "dev::doing", december(11));
        let label_changes = [&again, &first, &other, &removed];
        assert_eq!(
            label_added_at(&work_item, "dev::doing", &label_changes),
            december(11)
        );
    }

    #[test]
    fn history_of_other_labels_only_falls_back_to_creation() {
        let work_item = work_item(1, &["dev::doing"]);
        let other = added(1, "dev::review", december(10));
        assert_eq!(
            label_added_at(&work_item, "dev::doing", &[&other]),
            work_item.created_at
        );
    }
}
