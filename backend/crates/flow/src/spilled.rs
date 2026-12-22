//! Which line an open work item on no line fell off: the first line, in file order, whose category label it carries;
//! failing that, the first line naming a category whose step, storage, exit or parked label it carries without the category.
//! A line that is only for some work items claims only those.

use factory_domain::factory::Factory;
use factory_domain::work_item::WorkItem;

use crate::item_position::only_takes;

/// Asked only for open items that no line holds. `None`: no line claims the item, it is ore.
pub fn spilled_from_line(factory: &Factory, item: &WorkItem) -> Option<usize> {
    let carries = |label: &String| item.labels.contains(label);
    factory
        .lines
        .iter()
        .position(|line| {
            line.category.as_ref().is_some_and(carries) && only_takes(factory, line, item)
        })
        .or_else(|| {
            factory.lines.iter().position(|line| {
                line.category.is_some()
                    && only_takes(factory, line, item)
                    && (line.steps.iter().any(|step| carries(&step.label))
                        || line.exits.iter().any(|exit| carries(&exit.label))
                        || line
                            .storage
                            .as_ref()
                            .is_some_and(|storage| carries(&storage.label))
                        || line.parked.iter().any(|parked| carries(&parked.label)))
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        by_email, category_first, ends, factory, feeds, line, step, support_belts, with_category,
        with_parked, with_storage, work_item,
    };

    fn two_lines() -> Factory {
        factory(vec![
            with_category(
                line("spec", vec![step("spec::draft", 1, 1.0)], feeds("dev")),
                "cat::spec",
            ),
            line("split", vec![step("split::todo", 1, 1.0)], feeds("dev")),
            with_category(
                line("dev", vec![step("dev::doing", 1, 1.0)], ends()),
                "cat::dev",
            ),
        ])
    }

    #[test]
    fn an_item_carrying_the_category_of_a_line_fell_off_that_line() {
        let item = work_item(1, &["cat::dev", "dev::stale"]);
        assert_eq!(spilled_from_line(&two_lines(), &item), Some(2));
    }

    #[test]
    fn an_item_carrying_two_categories_fell_off_the_first_line_in_file_order() {
        let item = work_item(1, &["cat::dev", "cat::spec"]);
        assert_eq!(spilled_from_line(&two_lines(), &item), Some(0));
    }

    #[test]
    fn an_item_carrying_no_category_of_a_line_fell_off_none() {
        assert_eq!(
            spilled_from_line(&two_lines(), &work_item(1, &["cat::support"])),
            None
        );
        assert_eq!(spilled_from_line(&two_lines(), &work_item(1, &[])), None);
    }

    #[test]
    fn an_item_carrying_the_parked_label_of_a_line_without_its_category_fell_off_that_line() {
        let mut lines = two_lines();
        lines.lines[2] = with_parked(lines.lines[2].clone(), "dev::stale");
        let item = work_item(1, &["dev::stale"]);
        assert_eq!(spilled_from_line(&lines, &item), Some(2));
    }

    #[test]
    fn an_item_carrying_a_step_of_a_line_without_its_category_fell_off_that_line() {
        let item = work_item(1, &["dev::doing"]);
        assert_eq!(spilled_from_line(&two_lines(), &item), Some(2));
    }

    #[test]
    fn an_item_carrying_the_storage_label_of_a_line_without_its_category_fell_off_that_line() {
        let stored = factory(vec![with_category(
            with_storage(
                line("dev", vec![step("dev::doing", 1, 1.0)], ends()),
                "dev::backlog",
                None,
            ),
            "cat::dev",
        )]);
        let item = work_item(1, &["dev::backlog"]);
        assert_eq!(spilled_from_line(&stored, &item), Some(0));
    }

    #[test]
    fn the_category_of_a_line_wins_over_a_step_of_another_line() {
        // A request of the spec line waiting for a release: it stays beside spec.
        let item = work_item(1, &["cat::spec", "dev::doing"]);
        assert_eq!(spilled_from_line(&two_lines(), &item), Some(0));
    }

    #[test]
    fn a_bug_carrying_the_category_of_another_line_fell_off_that_line() {
        // bugs comes first in the file, but it is only for work items of no other category.
        let of_support = work_item(1, &["kind::bug", "cat::support"]);
        assert_eq!(spilled_from_line(&category_first(), &of_support), Some(2));
        let of_dev = work_item(2, &["kind::bug", "cat::dev", "bug::new"]);
        assert_eq!(spilled_from_line(&category_first(), &of_dev), Some(1));
    }

    #[test]
    fn a_work_item_that_is_only_a_bug_fell_off_the_bugs_line() {
        let item = work_item(1, &["kind::bug"]);
        assert_eq!(spilled_from_line(&category_first(), &item), Some(0));
    }

    #[test]
    fn among_lines_sharing_a_category_an_item_fell_off_the_first_that_takes_it() {
        let haropa = work_item(1, &["cat::support", "Haropa"]);
        assert_eq!(spilled_from_line(&support_belts(), &haropa), Some(1));
        assert_eq!(
            spilled_from_line(&support_belts(), &by_email(haropa)),
            Some(0)
        );
        let other = work_item(2, &["cat::support", "support::stale"]);
        assert_eq!(spilled_from_line(&support_belts(), &other), Some(2));
    }
}
