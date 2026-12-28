//! The priority of a work item, read from its scoped priority label (for example `priority::1`): a lower number comes first.

use factory_domain::aggregates::synced_work_item::work_item::WorkItem;
use factory_domain::label::Label;

/// The number after `prefix` in the item's labels; the smallest when it carries several, `None` when it carries none that parses.
pub fn work_item_priority(work_item: &WorkItem, prefix: &str) -> Option<u32> {
    work_item
        .labels
        .iter()
        .filter_map(|label: &Label| label.after_prefix(prefix)?.trim().parse::<u32>().ok())
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    #[test]
    fn the_priority_is_the_number_after_the_prefix() {
        let work_item: WorkItem =
            any_work_item().labelled(&["cat::dev", "dev::backlog", "priority::2"]);
        assert_eq!(work_item_priority(&work_item, "priority::"), Some(2));
    }

    #[test]
    fn a_work_item_without_a_priority_label_has_no_priority() {
        let work_item: WorkItem = any_work_item().labelled(&["cat::dev", "dev::backlog"]);
        assert_eq!(work_item_priority(&work_item, "priority::"), None);
    }

    #[test]
    fn a_priority_label_that_is_not_a_number_gives_no_priority() {
        let work_item: WorkItem = any_work_item().labelled(&["priority::high"]);
        assert_eq!(work_item_priority(&work_item, "priority::"), None);
    }

    #[test]
    fn several_priority_labels_keep_the_highest_priority() {
        let work_item: WorkItem = any_work_item().labelled(&["priority::3", "priority::1"]);
        assert_eq!(work_item_priority(&work_item, "priority::"), Some(1));
    }

    #[test]
    fn only_the_labels_with_the_configured_prefix_give_a_priority() {
        let work_item: WorkItem = any_work_item().labelled(&["priority::3", "prio::4"]);
        assert_eq!(work_item_priority(&work_item, "prio::"), Some(4));
    }
}
