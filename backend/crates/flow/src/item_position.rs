//! Where an open work item is. A line that names a category holds only the items carrying it; a line that names none holds
//! any item carrying one of its labels. A line that is only for some work items holds only those, and among lines sharing
//! a label an item goes to the first, in file order, that takes it. Lines naming different categories may share a label:
//! the category tells them apart. On a line that holds it, the item is at the step whose label it carries, in an exit of a line, in the storage of a line, set aside in one of its parked tanks, or not on the floor at all.

use chrono::{DateTime, Utc};
use factory_domain::factory::Factory;
use factory_domain::label_change::{LabelAction, LabelChange};
use factory_domain::line::Line;
use factory_domain::work_item::WorkItem;

use crate::client_of::client_of;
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
    /// Set aside in a parked tank of the line, named by its position among them.
    Parked {
        line: usize,
        tank: usize,
    },
    OffFloor,
}

/// Only work items in state `closed` are closed; any other state counts as open.
pub fn is_open(item: &WorkItem) -> bool {
    item.state != "closed"
}

/// Whether the item carries the category of a line other than `line`, naming another category.
fn carries_another_category(factory: &Factory, line: &Line, item: &WorkItem) -> bool {
    factory.lines.iter().any(|other| {
        other.category != line.category
            && other
                .category
                .as_ref()
                .is_some_and(|category| item.labels.contains(category))
    })
}

/// Whether the line's restriction lets the item in: its client, whether it was created by e-mail, and whether it
/// carries the category of another line. A line without a restriction lets every item in.
pub(crate) fn only_takes(factory: &Factory, line: &Line, item: &WorkItem) -> bool {
    line.only.as_ref().is_none_or(|only| {
        only.by_email
            .is_none_or(|by_email| by_email == item.created_by_email)
            && only.client.as_ref().is_none_or(|key| {
                client_of(&factory.clients, item).is_some_and(|client| &client.key == key)
            })
            && !(only.no_other_category && carries_another_category(factory, line, item))
    })
}

/// Whether the line may hold the item: it names no category or the item carries it, and its restriction lets the item in.
fn may_hold(factory: &Factory, line: &Line, item: &WorkItem) -> bool {
    line.category
        .as_ref()
        .is_none_or(|category| item.labels.contains(category))
        && only_takes(factory, line, item)
}

/// Whether two lines are belts of one process: they declare the same category, or share a step, storage, exit or parked label.
fn share_a_label(a: &Line, b: &Line) -> bool {
    let labels = |line: &'_ Line| -> Vec<String> {
        line.steps
            .iter()
            .map(|step| step.label.clone())
            .chain(line.exits.iter().map(|exit| exit.label.clone()))
            .chain(line.storage.iter().map(|storage| storage.label.clone()))
            .chain(line.parked.iter().map(|parked| parked.label.clone()))
            .collect()
    };
    let of_b = labels(b);
    (a.category.is_some() && a.category == b.category)
        || labels(a).iter().any(|label| of_b.contains(label))
}

/// For each line, whether it is the one to consider for the item: `lets_in` says so, and no earlier line sharing a
/// label with it does. Among the belts of one process an item goes to the first that takes it.
fn first_takers(factory: &Factory, lets_in: impl Fn(&Line) -> bool) -> Vec<bool> {
    let lets_in: Vec<bool> = factory.lines.iter().map(lets_in).collect();
    (0..factory.lines.len())
        .map(|index| {
            lets_in[index]
                && !(0..index).any(|earlier| {
                    lets_in[earlier]
                        && share_a_label(&factory.lines[earlier], &factory.lines[index])
                })
        })
        .collect()
}

/// Only the labels of the lines that hold the item count. An exit label wins over everything, then a parked label
/// (the item is set aside, wherever it was; among the tanks of a line, the first in file order whose label it carries). A step label wins over a storage label (the item has started).
/// Among several step labels, the most recently entered wins; on a tie, the later in file order.
/// Among several storage labels (of different lines), the first line in file order wins.
pub fn item_position(factory: &Factory, item: &WorkItem, history: &[&LabelChange]) -> ItemPosition {
    let holds = first_takers(factory, |line| may_hold(factory, line, item));
    for (line_index, line) in factory.lines.iter().enumerate() {
        if !holds[line_index] {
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
    for (line_index, line) in factory.lines.iter().enumerate() {
        if !holds[line_index] {
            continue;
        }
        if let Some(tank) = line
            .parked
            .iter()
            .position(|parked| item.labels.contains(&parked.label))
        {
            return ItemPosition::Parked {
                line: line_index,
                tank,
            };
        }
    }
    let carried: Vec<(StepAt, DateTime<Utc>)> = StepAt::all(factory)
        .filter(|at| holds[at.line] && item.labels.contains(&at.step_in(factory).label))
        .map(|at| {
            (
                at,
                step_entered_at(item, &at.step_in(factory).label, history),
            )
        })
        .collect();
    match carried.iter().max_by_key(|(_, entered_at)| *entered_at) {
        None => factory
            .lines
            .iter()
            .enumerate()
            .find_map(|(line, l)| {
                let storage = l.storage.as_ref()?;
                (holds[line] && item.labels.contains(&storage.label)).then(|| {
                    ItemPosition::InStorage {
                        line,
                        entered_at: step_entered_at(item, &storage.label, history),
                    }
                })
            })
            .unwrap_or(ItemPosition::OffFloor),
        Some(&(at, entered_at)) => ItemPosition::AtStep {
            at,
            entered_at,
            several_steps: carried.len() > 1,
        },
    }
}

/// The step an item was at most recently, judged from its current labels and from every step label ever added to it.
/// Among lines sharing a step label, only the first whose restriction lets the item in counts; an item carrying the
/// category of a line is not looked for on a line naming another category.
pub fn last_step(factory: &Factory, item: &WorkItem, history: &[&LabelChange]) -> Option<StepAt> {
    let considered = first_takers(factory, |line| {
        only_takes(factory, line, item)
            && (line
                .category
                .as_ref()
                .is_none_or(|category| item.labels.contains(category))
                || !carries_another_category(factory, line, item))
    });
    StepAt::all(factory)
        .filter(|at| {
            let label = &at.step_in(factory).label;
            considered[at.line]
                && (item.labels.contains(label)
                    || history.iter().any(|change| {
                        change.action == LabelAction::Added && &change.label == label
                    }))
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
        added, at, by_email, category_first, ends, factory, feeds, line, step, support_belts,
        with_category, with_exit, with_parked, with_storage, work_item,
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

    #[test]
    fn a_work_item_that_is_only_a_bug_is_on_the_bugs_line() {
        let item = work_item(1, &["kind::bug", "bug::new"]);
        assert!(matches!(
            item_position(&category_first(), &item, &[]),
            ItemPosition::InStorage { line: 0, .. }
        ));
    }

    #[test]
    fn a_bug_carrying_the_category_of_another_line_is_not_on_the_bugs_line() {
        // A development ticket that is also a bug: its `bug::new` label does not store it with the bugs.
        let item = work_item(1, &["kind::bug", "cat::dev", "bug::new"]);
        assert_eq!(
            item_position(&category_first(), &item, &[]),
            ItemPosition::OffFloor
        );
    }

    #[test]
    fn a_bug_carrying_the_category_of_another_line_is_at_its_step_on_that_line() {
        let item = work_item(1, &["kind::bug", "cat::dev", "dev::doing"]);
        assert_eq!(
            item_position(&category_first(), &item, &[]),
            ItemPosition::AtStep {
                at: StepAt { line: 1, step: 0 },
                entered_at: item.created_at,
                several_steps: false,
            }
        );
    }

    #[test]
    fn a_step_label_shared_by_two_lines_places_the_item_on_the_line_of_its_category() {
        let step_of =
            |labels: &[&str]| match item_position(&category_first(), &work_item(1, labels), &[]) {
                ItemPosition::AtStep {
                    at, several_steps, ..
                } => {
                    assert!(!several_steps);
                    Some(at)
                }
                _ => None,
            };
        // A support request waiting for the release that fixes it.
        assert_eq!(
            step_of(&["cat::support", "dev::go-prod"]),
            Some(StepAt { line: 2, step: 1 })
        );
        assert_eq!(
            step_of(&["cat::dev", "dev::go-prod"]),
            Some(StepAt { line: 1, step: 1 })
        );
        // Both categories: the first of the two lines in file order.
        assert_eq!(
            step_of(&["cat::support", "cat::dev", "dev::go-prod"]),
            Some(StepAt { line: 1, step: 1 })
        );
    }

    #[test]
    fn the_last_step_of_a_closed_item_is_on_the_line_of_its_category_among_lines_sharing_a_label() {
        // dev and support share `dev::go-prod`: a closed support request still ended on the support line.
        let mut resolved = work_item(1, &["cat::support"]);
        resolved.state = "closed".to_string();
        let doing = added(1, "support::doing", at(8, 0));
        let go_prod = added(1, "dev::go-prod", at(9, 0));
        assert_eq!(
            last_step(&category_first(), &resolved, &[&doing]),
            Some(StepAt { line: 2, step: 0 })
        );
        assert_eq!(
            last_step(&category_first(), &resolved, &[&doing, &go_prod]),
            Some(StepAt { line: 2, step: 1 })
        );
        let mut released = work_item(2, &["cat::dev"]);
        released.state = "closed".to_string();
        let released_go_prod = added(2, "dev::go-prod", at(9, 0));
        assert_eq!(
            last_step(&category_first(), &released, &[&released_go_prod]),
            Some(StepAt { line: 1, step: 1 })
        );
    }

    fn belt_of(item: &WorkItem) -> Option<usize> {
        match item_position(&support_belts(), item, &[]) {
            ItemPosition::AtStep {
                at, several_steps, ..
            } => {
                // One line only takes the item, although three carry the label.
                assert!(!several_steps);
                Some(at.line)
            }
            ItemPosition::InStorage { line, .. } => Some(line),
            _ => None,
        }
    }

    /// dev names the category `cat::dev` and parks `dev::stale`, then `waiting::client`; ops names no category and parks `ops::later`.
    fn parking() -> Factory {
        let mut factory = parking_once();
        factory.lines[0] = with_parked(factory.lines[0].clone(), "waiting::client");
        factory
    }

    fn parking_once() -> Factory {
        factory(vec![
            with_parked(
                with_category(
                    with_storage(
                        line("dev", vec![step("dev::doing", 1, 1.0)], ends()),
                        "dev::backlog",
                        None,
                    ),
                    "cat::dev",
                ),
                "dev::stale",
            ),
            with_parked(
                line("ops", vec![step("ops::doing", 1, 1.0)], ends()),
                "ops::later",
            ),
        ])
    }

    #[test]
    fn an_item_with_the_category_and_the_parked_label_of_a_line_is_parked_on_it() {
        let item = work_item(1, &["cat::dev", "dev::stale"]);
        assert_eq!(
            item_position(&parking(), &item, &[]),
            ItemPosition::Parked { line: 0, tank: 0 }
        );
    }

    #[test]
    fn the_parked_label_wins_over_a_step_or_storage_label_of_the_line() {
        let at_step = work_item(1, &["cat::dev", "dev::stale", "dev::doing"]);
        let stored = work_item(2, &["cat::dev", "dev::stale", "dev::backlog"]);
        for item in [at_step, stored] {
            assert_eq!(
                item_position(&parking(), &item, &[]),
                ItemPosition::Parked { line: 0, tank: 0 }
            );
        }
    }

    #[test]
    fn an_item_with_the_label_of_the_second_tank_of_a_line_is_parked_in_that_tank() {
        let item = work_item(1, &["cat::dev", "waiting::client"]);
        assert_eq!(
            item_position(&parking(), &item, &[]),
            ItemPosition::Parked { line: 0, tank: 1 }
        );
    }

    #[test]
    fn an_item_with_the_labels_of_two_tanks_of_a_line_is_parked_in_the_first() {
        let item = work_item(1, &["waiting::client", "cat::dev", "dev::stale"]);
        assert_eq!(
            item_position(&parking(), &item, &[]),
            ItemPosition::Parked { line: 0, tank: 0 }
        );
    }

    #[test]
    fn the_parked_label_without_the_category_of_the_line_parks_nothing() {
        let item = work_item(1, &["dev::stale"]);
        assert_eq!(
            item_position(&parking(), &item, &[]),
            ItemPosition::OffFloor
        );
    }

    #[test]
    fn a_line_naming_no_category_parks_on_its_parked_label_alone() {
        let item = work_item(1, &["ops::later"]);
        assert_eq!(
            item_position(&parking(), &item, &[]),
            ItemPosition::Parked { line: 1, tank: 0 }
        );
    }

    #[test]
    fn among_belts_sharing_a_parked_label_an_item_is_parked_on_the_first_that_takes_it() {
        let mut belts = support_belts();
        belts.lines = belts
            .lines
            .into_iter()
            .map(|belt| with_parked(belt, "support::stale"))
            .collect();
        let parked_on = |item: &WorkItem| item_position(&belts, item, &[]);
        let of_haropa = work_item(1, &["cat::support", "support::stale", "Haropa"]);
        assert_eq!(
            parked_on(&of_haropa),
            ItemPosition::Parked { line: 1, tank: 0 }
        );
        assert_eq!(
            parked_on(&by_email(of_haropa)),
            ItemPosition::Parked { line: 0, tank: 0 }
        );
        let of_nobody = work_item(2, &["cat::support", "support::stale"]);
        assert_eq!(
            parked_on(&of_nobody),
            ItemPosition::Parked { line: 2, tank: 0 }
        );
    }

    #[test]
    fn a_work_item_of_a_client_is_on_the_belt_of_that_client() {
        let item = work_item(1, &["cat::support", "support::doing", "Haropa"]);
        assert_eq!(belt_of(&item), Some(1));
    }

    #[test]
    fn the_client_is_also_told_by_the_project() {
        let mut item = work_item(1, &["cat::support", "support::doing"]);
        item.project_path = "acme/clients/haropa/support".to_string();
        assert_eq!(belt_of(&item), Some(1));
    }

    #[test]
    fn a_work_item_of_a_client_created_by_email_is_on_the_email_belt() {
        let item = by_email(work_item(1, &["cat::support", "support::doing", "Haropa"]));
        assert_eq!(belt_of(&item), Some(0));
    }

    #[test]
    fn a_work_item_of_no_listed_client_is_on_the_shared_belt_by_email_or_not() {
        let item = work_item(1, &["cat::support", "support::doing"]);
        assert_eq!(belt_of(&item), Some(2));
        assert_eq!(belt_of(&by_email(item)), Some(2));
    }

    #[test]
    fn the_storage_of_a_belt_takes_the_same_work_items_as_its_steps() {
        let stored = work_item(1, &["cat::support", "support::new", "Haropa"]);
        assert_eq!(belt_of(&stored), Some(1));
        assert_eq!(belt_of(&by_email(stored)), Some(0));
        assert_eq!(
            belt_of(&work_item(2, &["cat::support", "support::new"])),
            Some(2)
        );
    }
}
