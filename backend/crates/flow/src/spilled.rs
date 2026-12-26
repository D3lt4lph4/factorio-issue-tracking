//! Which line an open work item on no line fell off: the first line, in file order, whose category label it carries;
//! failing that, the first line naming a category whose step, storage, exit or parked label it carries without the category.
//! A line that is only for some work items claims only those.

use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::label::Label;
use factory_domain::work_item::WorkItem;

use crate::line_labels::line_labels;
use crate::line_taking_work_item::restriction_takes;

/// `None` when no line claims the item.
pub fn spilled_from_line(
    floor_configuration: &FloorConfiguration,
    work_item: &WorkItem,
) -> Option<usize> {
    let carries = |label: &Label| work_item.labels.contains(label);
    floor_configuration
        .lines
        .iter()
        .position(|line| {
            line.category.as_ref().is_some_and(carries)
                && restriction_takes(floor_configuration, line, work_item)
        })
        .or_else(|| {
            floor_configuration.lines.iter().position(|line| {
                line.category.is_some()
                    && restriction_takes(floor_configuration, line, work_item)
                    && line_labels(line).any(carries)
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    fn spec_split_and_dev_floor_configuration() -> FloorConfiguration {
        floor_configuration(vec![
            line("spec")
                .with_step(step("spec::draft"))
                .feeding("dev")
                .in_category("cat::spec"),
            line("split").with_step(step("split::todo")).feeding("dev"),
            line("dev")
                .with_step(step("dev::doing"))
                .in_category("cat::dev"),
        ])
    }

    #[test]
    fn a_work_item_carrying_the_category_of_a_line_fell_off_that_line() {
        let work_item: WorkItem = work_item(1).labelled(&["cat::dev", "dev::stale"]);
        assert_eq!(
            spilled_from_line(&spec_split_and_dev_floor_configuration(), &work_item),
            Some(2)
        );
    }

    #[test]
    fn a_work_item_carrying_two_categories_fell_off_the_first_line_in_file_order() {
        let work_item: WorkItem = work_item(1).labelled(&["cat::dev", "cat::spec"]);
        assert_eq!(
            spilled_from_line(&spec_split_and_dev_floor_configuration(), &work_item),
            Some(0)
        );
    }

    #[test]
    fn a_work_item_carrying_no_category_of_a_line_fell_off_none() {
        assert_eq!(
            spilled_from_line(
                &spec_split_and_dev_floor_configuration(),
                &work_item(1).labelled(&["cat::support"])
            ),
            None
        );
        assert_eq!(
            spilled_from_line(&spec_split_and_dev_floor_configuration(), &work_item(1)),
            None
        );
    }

    #[test]
    fn a_work_item_carrying_the_parked_label_of_a_line_without_its_category_fell_off_that_line() {
        let mut floor_configuration: FloorConfiguration = spec_split_and_dev_floor_configuration();
        floor_configuration.lines[2] = floor_configuration.lines[2]
            .clone()
            .with_parked_tank("dev::stale");
        let work_item: WorkItem = work_item(1).labelled(&["dev::stale"]);
        assert_eq!(spilled_from_line(&floor_configuration, &work_item), Some(2));
    }

    #[test]
    fn a_work_item_carrying_a_step_of_a_line_without_its_category_fell_off_that_line() {
        let work_item: WorkItem = work_item(1).labelled(&["dev::doing"]);
        assert_eq!(
            spilled_from_line(&spec_split_and_dev_floor_configuration(), &work_item),
            Some(2)
        );
    }

    #[test]
    fn a_work_item_carrying_the_storage_label_of_a_line_without_its_category_fell_off_that_line() {
        let floor_configuration: FloorConfiguration = floor_configuration(vec![
            line("dev")
                .with_step(step("dev::doing"))
                .with_storage("dev::backlog")
                .in_category("cat::dev"),
        ]);
        let work_item: WorkItem = work_item(1).labelled(&["dev::backlog"]);
        assert_eq!(spilled_from_line(&floor_configuration, &work_item), Some(0));
    }

    #[test]
    fn the_category_of_a_line_wins_over_a_step_of_another_line() {
        // A request of the spec line waiting for a release: it stays beside spec.
        let work_item: WorkItem = work_item(1).labelled(&["cat::spec", "dev::doing"]);
        assert_eq!(
            spilled_from_line(&spec_split_and_dev_floor_configuration(), &work_item),
            Some(0)
        );
    }

    #[test]
    fn a_bug_carrying_the_category_of_another_line_fell_off_that_line() {
        // bugs comes first in the file, but it is only for work items of no other category.
        let of_support: WorkItem = work_item(1).labelled(&["kind::bug", "cat::support"]);
        assert_eq!(
            spilled_from_line(&bugs_dev_and_support_floor_configuration(), &of_support),
            Some(2)
        );
        let of_dev: WorkItem = work_item(2).labelled(&["kind::bug", "cat::dev", "bug::new"]);
        assert_eq!(
            spilled_from_line(&bugs_dev_and_support_floor_configuration(), &of_dev),
            Some(1)
        );
    }

    #[test]
    fn a_work_item_that_is_only_a_bug_fell_off_the_bugs_line() {
        let work_item: WorkItem = work_item(1).labelled(&["kind::bug"]);
        assert_eq!(
            spilled_from_line(&bugs_dev_and_support_floor_configuration(), &work_item),
            Some(0)
        );
    }

    #[test]
    fn among_lines_sharing_a_category_a_work_item_fell_off_the_first_that_takes_it() {
        let of_haropa: WorkItem = work_item(1).labelled(&["cat::support", "Haropa"]);
        assert_eq!(
            spilled_from_line(&support_belts_floor_configuration(), &of_haropa),
            Some(1)
        );
        assert_eq!(
            spilled_from_line(
                &support_belts_floor_configuration(),
                &of_haropa.created_by_email()
            ),
            Some(0)
        );
        let of_nobody: WorkItem = work_item(2).labelled(&["cat::support", "support::stale"]);
        assert_eq!(
            spilled_from_line(&support_belts_floor_configuration(), &of_nobody),
            Some(2)
        );
    }
}
