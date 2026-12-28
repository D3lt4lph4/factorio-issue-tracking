use chrono::{DateTime, Utc};
use factory_domain::aggregates::synced_work_item::label_change::LabelAction;
use factory_domain::label::Label;

use crate::world::World;
use crate::world::label_change::LabelChange;

impl World {
    /// Adds a label, with its label change; nothing happens when the issue already has it.
    pub fn add_label(&mut self, issue_id: i64, label: &Label, added_at: DateTime<Utc>) {
        if self.issue(issue_id).has_label(label) {
            return;
        }
        self.issue_mut(issue_id).labels.push(label.clone());
        self.record_label_change(LabelChange {
            id: self.next_label_change_id(),
            issue_id,
            label: label.clone(),
            label_action: LabelAction::Added,
            changed_at: added_at,
        });
    }

    /// Removes a label, with its label change; nothing happens when the issue does not have it.
    pub fn remove_label(&mut self, issue_id: i64, label: &Label, removed_at: DateTime<Utc>) {
        if !self.issue(issue_id).has_label(label) {
            return;
        }
        self.issue_mut(issue_id)
            .labels
            .retain(|kept_label: &Label| kept_label != label);
        self.record_label_change(LabelChange {
            id: self.next_label_change_id(),
            issue_id,
            label: label.clone(),
            label_action: LabelAction::Removed,
            changed_at: removed_at,
        });
    }

    /// When the issue last received a label it has or had.
    pub fn label_added_at(&self, issue_id: i64, label: &Label) -> DateTime<Utc> {
        self.label_changes
            .iter()
            .rev()
            .find(|label_change: &&LabelChange| {
                label_change.issue_id == issue_id
                    && label_change.label_action == LabelAction::Added
                    && &label_change.label == label
            })
            .unwrap_or_else(|| panic!("the issue {issue_id} never received the label `{label}`"))
            .changed_at
    }

    fn next_label_change_id(&self) -> i64 {
        self.label_changes.len() as i64 + 1
    }

    fn record_label_change(&mut self, label_change: LabelChange) {
        self.touch_issue(label_change.issue_id, label_change.changed_at);
        self.label_changes.push(label_change);
    }
}

#[cfg(test)]
mod tests {
    use chrono::Duration;

    use super::*;
    use crate::test_fixtures::{empty_world, example_now, issue_created_at};

    /// An instant of the tests, by how long after the issue was created it is.
    fn hours_after_creation(hour_count: i64) -> DateTime<Utc> {
        example_now() + Duration::hours(hour_count)
    }

    fn doing_label() -> Label {
        Label::from("dev::doing")
    }

    #[test]
    fn a_label_the_issue_already_has_is_not_added_again() {
        let mut world: World = empty_world();
        let issue_id: i64 = issue_created_at(example_now()).add_to(&mut world);
        world.add_label(issue_id, &doing_label(), hours_after_creation(1));
        world.add_label(issue_id, &doing_label(), hours_after_creation(2));
        assert_eq!(world.issue(issue_id).labels, [doing_label()]);
        assert_eq!(world.label_changes.len(), 1);
    }

    #[test]
    fn a_label_the_issue_no_longer_has_is_not_removed_again() {
        let mut world: World = empty_world();
        let issue_id: i64 = issue_created_at(example_now()).add_to(&mut world);
        world.add_label(issue_id, &doing_label(), hours_after_creation(1));
        world.remove_label(issue_id, &doing_label(), hours_after_creation(2));
        world.remove_label(issue_id, &doing_label(), hours_after_creation(3));
        assert!(world.issue(issue_id).labels.is_empty());
        let label_actions: Vec<LabelAction> = world
            .label_changes
            .iter()
            .map(|label_change: &LabelChange| label_change.label_action)
            .collect();
        assert_eq!(label_actions, [LabelAction::Added, LabelAction::Removed]);
    }

    #[test]
    fn an_issue_is_updated_at_its_last_label_change() {
        let mut world: World = empty_world();
        let issue_id: i64 = issue_created_at(example_now()).add_to(&mut world);
        world.add_label(issue_id, &doing_label(), hours_after_creation(1));
        world.remove_label(issue_id, &doing_label(), hours_after_creation(2));
        assert_eq!(world.issue(issue_id).updated_at, hours_after_creation(2));
    }

    #[test]
    fn a_label_received_twice_counts_from_the_second_time() {
        let mut world: World = empty_world();
        let issue_id: i64 = issue_created_at(example_now()).add_to(&mut world);
        world.add_label(issue_id, &doing_label(), hours_after_creation(1));
        world.remove_label(issue_id, &doing_label(), hours_after_creation(2));
        world.add_label(issue_id, &doing_label(), hours_after_creation(3));
        assert_eq!(
            world.label_added_at(issue_id, &doing_label()),
            hours_after_creation(3)
        );
    }
}
