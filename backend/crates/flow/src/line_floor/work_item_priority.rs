//! The priority of a work item, read from its scoped priority label (for example `priority::1`): a lower number comes first.

use factory_domain::work_item::WorkItem;

/// The number after `prefix` in the item's labels; the smallest when it carries several, `None` when it carries none that parses.
pub fn work_item_priority(work_item: &WorkItem, prefix: &str) -> Option<u32> {
    work_item
        .labels
        .iter()
        .filter_map(|label| label.after_prefix(prefix)?.trim().parse::<u32>().ok())
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    #[test]
    fn the_number_after_the_prefix() {
        let work_item: WorkItem = work_item(1).labelled(&["dev::backlog", "priority::2"]);
        assert_eq!(work_item_priority(&work_item, "priority::"), Some(2));
    }

    #[test]
    fn no_priority_label_or_one_that_is_not_a_number() {
        assert_eq!(
            work_item_priority(&work_item(1).labelled(&["dev::backlog"]), "priority::"),
            None
        );
        assert_eq!(
            work_item_priority(&work_item(1).labelled(&["priority::high"]), "priority::"),
            None
        );
    }

    #[test]
    fn several_priority_labels_keep_the_highest_priority() {
        let work_item: WorkItem = work_item(1).labelled(&["priority::3", "priority::1"]);
        assert_eq!(work_item_priority(&work_item, "priority::"), Some(1));
    }

    #[test]
    fn the_configured_prefix_is_used() {
        let work_item: WorkItem = work_item(1).labelled(&["priority::3", "prio::4"]);
        assert_eq!(work_item_priority(&work_item, "prio::"), Some(4));
    }
}
