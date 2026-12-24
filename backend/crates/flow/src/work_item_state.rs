//! Whether a work item is open.

use factory_domain::work_item::WorkItem;

/// Only work items in state `closed` are closed; any other state counts as open.
pub fn is_open(work_item: &WorkItem) -> bool {
    work_item.state != "closed"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::work_item;

    #[test]
    fn closed_state_is_not_open() {
        let mut work_item = work_item(1, &[]);
        assert!(is_open(&work_item));
        work_item.state = "closed".to_string();
        assert!(!is_open(&work_item));
    }
}
