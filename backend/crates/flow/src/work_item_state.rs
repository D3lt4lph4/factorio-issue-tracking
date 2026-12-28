//! Whether a work item is open.

use factory_domain::aggregates::synced_work_item::work_item::WorkItem;

/// Only work items in state `closed` are closed; any other state counts as open.
pub fn is_open(work_item: &WorkItem) -> bool {
    work_item.state != "closed"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    #[test]
    fn a_work_item_in_state_opened_is_open() {
        let opened_work_item: WorkItem = WorkItem {
            state: "opened".to_string(),
            ..any_work_item()
        };
        assert!(is_open(&opened_work_item));
    }

    #[test]
    fn a_work_item_in_state_closed_is_not_open() {
        let closed_work_item: WorkItem = WorkItem {
            state: "closed".to_string(),
            ..any_work_item()
        };
        assert!(!is_open(&closed_work_item));
    }
}
