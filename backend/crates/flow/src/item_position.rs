//! Where an open work item is. A line that names a category holds only the items carrying it; a line that names none holds
//! any item carrying one of its labels. On a line that holds it, the item is at the step whose label it carries, in an exit of a line, in the storage of a line, or not on the floor at all.

use chrono::{DateTime, Utc};
use factory_domain::factory::Factory;
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::line::Line;
use factory_domain::work_item::WorkItem;

use crate::step_at::StepAt;
use crate::time_in_step::step_entered_at;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ItemPosition {
    AtStep {
        at: StepAt,
        entered_at: DateTime<Utc>,
        /// The item carries two or more step labels; it is placed at the one it entered last.
        several_steps: bool,
    },
    InExit {
        line: usize,
        exit: usize,
    },
    /// Not started: waiting in the storage of the line, since `entered_at`.
    InStorage {
        line: usize,
        entered_at: DateTime<Utc>,
    },
    OffFloor,
}

/// Only work items in state `closed` are closed; any other state counts as open.
pub fn is_open(item: &WorkItem) -> bool {
    item.state != "closed"
}

/// Whether the line may hold the item: it names no category, or the item carries it.
fn may_hold(line: &Line, item: &WorkItem) -> bool {
    line.category
        .as_ref()
        .is_none_or(|category| item.labels.contains(category))
}

/// Only the labels of the lines that may hold the item count. An exit label wins over everything. A step label wins over a storage label (the item has started).
/// Among several step labels, the most recently entered wins; on a tie, the later in file order.
/// Among several storage labels (of different lines), the first line in file order wins.
pub fn item_position(factory: &Factory, item: &WorkItem, history: &[&LabelChange]) -> ItemPosition {
    for (line_index, line) in factory.lines.iter().enumerate() {
        if !may_hold(line, item) {
            continue;
        }
        if let Some(exit) = line
            .exits
            .iter()
            .position(|exit| item.labels.contains(&exit.label))
        {
            return ItemPosition::InExit {
                line: line_index,
                exit,
            };
        }
    }
    let carried: Vec<(StepAt, DateTime<Utc>)> = StepAt::all(factory)
        .filter(|at| {
            may_hold(at.line_in(factory), item) && item.labels.contains(&at.step_in(factory).label)
        })
        .map(|at| {
            (
                at,
                step_entered_at(item, &at.step_in(factory).label, history),
            )
        })
        .collect();
    match carried.iter().max_by_key(|(_, entered_at)| *entered_at) {
        None => in_storage(factory, item, history),
        Some(&(at, entered_at)) => ItemPosition::AtStep {
            at,
            entered_at,
            several_steps: carried.len() > 1,
        },
    }
}

fn in_storage(factory: &Factory, item: &WorkItem, history: &[&LabelChange]) -> ItemPosition {
    factory
        .lines
        .iter()
        .enumerate()
        .find_map(|(line, l)| {
            let storage = l.storage.as_ref()?;
            (may_hold(l, item) && item.labels.contains(&storage.label)).then(|| {
                ItemPosition::InStorage {
                    line,
                    entered_at: step_entered_at(item, &storage.label, history),
                }
            })
        })
        .unwrap_or(ItemPosition::OffFloor)
}

/// The step an item was at most recently, judged from its current labels and from every step label ever added to it.
pub fn last_step(factory: &Factory, item: &WorkItem, history: &[&LabelChange]) -> Option<StepAt> {
    StepAt::all(factory)
        .filter(|at| {
            let label = &at.step_in(factory).label;
            item.labels.contains(label)
                || history
                    .iter()
                    .any(|change| change.action == LabelAction::Added && &change.label == label)
        })
        .map(|at| {
            (
                at,
                step_entered_at(item, &at.step_in(factory).label, history),
            )
        })
        .max_by_key(|(_, entered_at)| *entered_at)
        .map(|(at, _)| at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        added, at, ends, factory, feeds, line, step, with_category, with_exit, with_storage,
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
    fn one_step_label_places_the_item_there() {
        let item = work_item(1, &["dev::review", "bug"]);
        assert_eq!(
            item_position(&two_lines(), &item, &[]),
            ItemPosition::AtStep {
                at: StepAt { line: 1, step: 1 },
                entered_at: item.created_at,
                several_steps: false,
            }
        );
    }

    #[test]
    fn exit_label_counts_in_the_exit() {
        let item = work_item(1, &["spec::no-dev", "spec::draft"]);
        assert_eq!(
            item_position(&two_lines(), &item, &[]),
            ItemPosition::InExit { line: 0, exit: 0 }
        );
    }

    #[test]
    fn no_line_label_is_off_the_floor() {
        let item = work_item(1, &["bug", "priority::high"]);
        assert_eq!(
            item_position(&two_lines(), &item, &[]),
            ItemPosition::OffFloor
        );
    }

    #[test]
    fn storage_label_alone_puts_the_item_in_the_storage_since_the_label_was_added() {
        let item = work_item(1, &["dev::backlog", "priority::2"]);
        let stored = added(1, "dev::backlog", at(9, 0));
        assert_eq!(
            item_position(&two_lines(), &item, &[&stored]),
            ItemPosition::InStorage {
                line: 1,
                entered_at: at(9, 0)
            }
        );
    }

    #[test]
    fn a_step_label_wins_over_the_storage_label() {
        let item = work_item(1, &["dev::backlog", "spec::draft"]);
        assert!(matches!(
            item_position(&two_lines(), &item, &[]),
            ItemPosition::AtStep { .. }
        ));
    }

    #[test]
    fn an_exit_label_wins_over_the_storage_label() {
        let item = work_item(1, &["dev::backlog", "spec::no-dev"]);
        assert_eq!(
            item_position(&two_lines(), &item, &[]),
            ItemPosition::InExit { line: 0, exit: 0 }
        );
    }

    #[test]
    fn two_step_labels_place_the_item_at_the_most_recent() {
        let item = work_item(1, &["spec::draft", "dev::doing"]);
        let into_draft = added(1, "spec::draft", at(9, 0));
        let into_doing = added(1, "dev::doing", at(8, 0));
        assert_eq!(
            item_position(&two_lines(), &item, &[&into_draft, &into_doing]),
            ItemPosition::AtStep {
                at: StepAt { line: 0, step: 0 },
                entered_at: at(9, 0),
                several_steps: true,
            }
        );
    }

    #[test]
    fn closed_state_is_not_open() {
        let mut item = work_item(1, &[]);
        assert!(is_open(&item));
        item.state = "closed".to_string();
        assert!(!is_open(&item));
    }

    #[test]
    fn last_step_uses_history_when_labels_were_removed() {
        let item = work_item(1, &[]);
        let doing = added(1, "dev::doing", at(8, 0));
        let review = added(1, "dev::review", at(9, 0));
        assert_eq!(
            last_step(&two_lines(), &item, &[&review, &doing]),
            Some(StepAt { line: 1, step: 1 })
        );
        assert_eq!(last_step(&two_lines(), &item, &[]), None);
    }

    /// spec (category `cat::spec`, an exit) feeds dev (category `cat::dev`, a storage); split has no category.
    fn categorised() -> Factory {
        factory(vec![
            with_category(
                with_exit(
                    line("spec", vec![step("spec::draft", 1, 1.0)], feeds("dev")),
                    "spec::no-dev",
                ),
                "cat::spec",
            ),
            line("split", vec![step("split::todo", 1, 1.0)], feeds("dev")),
            with_category(
                with_storage(
                    line("dev", vec![step("dev::doing", 1, 1.0)], ends()),
                    "dev::backlog",
                    None,
                ),
                "cat::dev",
            ),
        ])
    }

    #[test]
    fn on_a_line_with_a_category_the_step_label_and_the_category_place_the_item() {
        let item = work_item(1, &["cat::dev", "dev::doing"]);
        assert!(matches!(
            item_position(&categorised(), &item, &[]),
            ItemPosition::AtStep {
                at: StepAt { line: 2, step: 0 },
                ..
            }
        ));
    }

    #[test]
    fn on_a_line_with_a_category_the_step_label_alone_does_not_place_the_item() {
        let item = work_item(1, &["dev::doing"]);
        assert_eq!(
            item_position(&categorised(), &item, &[]),
            ItemPosition::OffFloor
        );
    }

    #[test]
    fn on_a_line_with_a_category_the_storage_label_alone_does_not_store_the_item() {
        assert_eq!(
            item_position(&categorised(), &work_item(1, &["dev::backlog"]), &[]),
            ItemPosition::OffFloor
        );
        assert!(matches!(
            item_position(
                &categorised(),
                &work_item(2, &["cat::dev", "dev::backlog"]),
                &[]
            ),
            ItemPosition::InStorage { line: 2, .. }
        ));
    }

    #[test]
    fn on_a_line_with_a_category_the_exit_label_alone_does_not_count_in_the_exit() {
        assert_eq!(
            item_position(&categorised(), &work_item(1, &["spec::no-dev"]), &[]),
            ItemPosition::OffFloor
        );
        assert_eq!(
            item_position(
                &categorised(),
                &work_item(2, &["cat::spec", "spec::no-dev"]),
                &[]
            ),
            ItemPosition::InExit { line: 0, exit: 0 }
        );
    }

    #[test]
    fn on_a_line_without_a_category_the_step_label_alone_places_the_item() {
        let item = work_item(1, &["split::todo"]);
        assert!(matches!(
            item_position(&categorised(), &item, &[]),
            ItemPosition::AtStep {
                at: StepAt { line: 1, step: 0 },
                ..
            }
        ));
    }

    #[test]
    fn a_step_label_without_its_category_does_not_count_as_a_second_step() {
        // The category of spec and a step of each line: only the step of spec places the item.
        let item = work_item(1, &["cat::spec", "spec::draft", "dev::doing"]);
        let into_doing = added(1, "dev::doing", at(9, 0));
        assert_eq!(
            item_position(&categorised(), &item, &[&into_doing]),
            ItemPosition::AtStep {
                at: StepAt { line: 0, step: 0 },
                entered_at: item.created_at,
                several_steps: false,
            }
        );
    }
}
