//! When an item entered a step (the last time its label was added, else the item's creation) and how many working days ago.

use chrono::{DateTime, Utc};
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::work_item::WorkItem;

use crate::working_days::working_days_between;

/// `history` is the label history of this work item, in any order.
pub fn step_entered_at(item: &WorkItem, label: &str, history: &[&LabelChange]) -> DateTime<Utc> {
    history
        .iter()
        .filter(|change| change.action == LabelAction::Added && change.label == label)
        .map(|change| change.changed_at)
        .max()
        .unwrap_or(item.created_at)
}

pub fn days_in_step(entered_at: DateTime<Utc>, now: DateTime<Utc>) -> f64 {
    working_days_between(entered_at, now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{added, at, work_item};

    #[test]
    fn no_history_means_the_creation_time() {
        let item = work_item(1, &["dev::doing"]);
        assert_eq!(step_entered_at(&item, "dev::doing", &[]), item.created_at);
    }

    #[test]
    fn the_last_addition_of_the_label_counts() {
        let item = work_item(1, &["dev::doing"]);
        let first = added(1, "dev::doing", at(8, 0));
        let other = added(1, "dev::review", at(10, 0));
        let mut removed = added(1, "dev::doing", at(9, 0));
        removed.action = LabelAction::Removed;
        let again = added(1, "dev::doing", at(11, 0));
        let history = [&again, &first, &other, &removed];
        assert_eq!(step_entered_at(&item, "dev::doing", &history), at(11, 0));
    }

    #[test]
    fn history_of_other_labels_only_falls_back_to_creation() {
        let item = work_item(1, &["dev::doing"]);
        let other = added(1, "dev::review", at(10, 0));
        assert_eq!(
            step_entered_at(&item, "dev::doing", &[&other]),
            item.created_at
        );
    }

    #[test]
    fn days_are_working_days() {
        // Thursday noon to Monday noon.
        assert_eq!(days_in_step(at(10, 12), at(14, 12)), 2.0);
    }
}
