//! Which line an open work item on no line fell off: the first line, in file order, whose category label it carries;
//! failing that, the first line naming a category whose step, storage, exit or parked label it carries without the category.
//! A line that is only for some work items claims only those.

use factory_domain::floor_configuration::FloorConfiguration;
use factory_domain::label::Label;
use factory_domain::line::Line;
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
        .position(|line: &Line| {
            line.category.as_ref().is_some_and(carries)
                && restriction_takes(floor_configuration, line, work_item)
        })
        .or_else(|| {
            floor_configuration.lines.iter().position(|line: &Line| {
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

    /// `spec` (category `cat::spec`) and `split`, which has no category, feed `dev` (category `cat::dev`, storage
    /// `dev::backlog`, parked tank `dev::stale`).
    fn spec_split_and_dev_floor_configuration() -> FloorConfiguration {
        floor_configuration(vec![
            line("spec")
                .with_step(step("spec::draft"))
                .feeding("dev")
                .in_category("cat::spec"),
            line("split").with_step(step("split::todo")).feeding("dev"),
            line("dev")
                .with_step(step("dev::doing"))
                .with_storage("dev::backlog")
                .with_parked_tank("dev::stale")
                .in_category("cat::dev"),
        ])
    }

    /// The key of the line that a work item with these labels fell off.
    fn line_key_spilling(
        floor_configuration: &FloorConfiguration,
        labels: &[&str],
    ) -> Option<String> {
        let work_item: WorkItem = any_work_item().labelled(labels);
        line_key_at(
            floor_configuration,
            spilled_from_line(floor_configuration, &work_item),
        )
        .map(str::to_string)
    }

    #[test]
    fn a_work_item_carrying_the_category_of_a_line_fell_off_that_line() {
        assert_eq!(
            line_key_spilling(&spec_split_and_dev_floor_configuration(), &["cat::dev"]),
            Some("dev".to_string())
        );
    }

    #[test]
    fn a_work_item_carrying_two_categories_fell_off_the_first_line_in_file_order() {
        assert_eq!(
            line_key_spilling(
                &spec_split_and_dev_floor_configuration(),
                &["cat::dev", "cat::spec"]
            ),
            Some("spec".to_string())
        );
    }

    #[test]
    fn a_work_item_carrying_a_category_of_no_line_fell_off_none() {
        assert_eq!(
            line_key_spilling(&spec_split_and_dev_floor_configuration(), &["cat::support"]),
            None
        );
    }

    #[test]
    fn a_work_item_without_labels_fell_off_no_line() {
        assert_eq!(
            line_key_spilling(&spec_split_and_dev_floor_configuration(), &[]),
            None
        );
    }

    #[test]
    fn a_work_item_carrying_the_parked_label_of_a_line_without_its_category_fell_off_that_line() {
        assert_eq!(
            line_key_spilling(&spec_split_and_dev_floor_configuration(), &["dev::stale"]),
            Some("dev".to_string())
        );
    }

    #[test]
    fn a_work_item_carrying_a_step_of_a_line_without_its_category_fell_off_that_line() {
        assert_eq!(
            line_key_spilling(&spec_split_and_dev_floor_configuration(), &["dev::doing"]),
            Some("dev".to_string())
        );
    }

    #[test]
    fn a_work_item_carrying_the_storage_label_of_a_line_without_its_category_fell_off_that_line() {
        assert_eq!(
            line_key_spilling(&spec_split_and_dev_floor_configuration(), &["dev::backlog"]),
            Some("dev".to_string())
        );
    }

    #[test]
    fn the_category_of_a_line_wins_over_a_step_of_another_line() {
        // A request of the spec line waiting for a release: it stays beside spec.
        assert_eq!(
            line_key_spilling(
                &spec_split_and_dev_floor_configuration(),
                &["cat::spec", "dev::doing"]
            ),
            Some("spec".to_string())
        );
    }

    // bugs comes first in the file, but it is only for work items of no other category.

    #[test]
    fn a_bug_carrying_the_category_of_another_line_fell_off_that_line() {
        assert_eq!(
            line_key_spilling(
                &bugs_dev_and_support_floor_configuration(),
                &["kind::bug", "cat::support"]
            ),
            Some("support".to_string())
        );
    }

    #[test]
    fn a_bug_carrying_the_category_of_another_line_fell_off_that_line_even_with_a_label_of_bugs() {
        assert_eq!(
            line_key_spilling(
                &bugs_dev_and_support_floor_configuration(),
                &["kind::bug", "cat::dev", "bug::new"]
            ),
            Some("dev".to_string())
        );
    }

    #[test]
    fn a_work_item_that_is_only_a_bug_fell_off_the_bugs_line() {
        assert_eq!(
            line_key_spilling(&bugs_dev_and_support_floor_configuration(), &["kind::bug"]),
            Some("bugs".to_string())
        );
    }

    // The three support belts share the category `cat::support`.

    #[test]
    fn a_work_item_of_a_client_fell_off_the_belt_of_that_client() {
        assert_eq!(
            line_key_spilling(
                &support_belts_floor_configuration(),
                &["cat::support", "Haropa"]
            ),
            Some("haropa".to_string())
        );
    }

    #[test]
    fn a_work_item_of_a_client_created_by_email_fell_off_the_email_belt() {
        let floor_configuration: FloorConfiguration = support_belts_floor_configuration();
        let work_item_of_haropa_by_email: WorkItem = any_work_item()
            .labelled(&["cat::support", "Haropa"])
            .created_by_email();
        assert_eq!(
            line_key_at(
                &floor_configuration,
                spilled_from_line(&floor_configuration, &work_item_of_haropa_by_email)
            ),
            Some("haropa-email")
        );
    }

    #[test]
    fn a_work_item_of_no_listed_client_fell_off_the_shared_belt() {
        assert_eq!(
            line_key_spilling(&support_belts_floor_configuration(), &["cat::support"]),
            Some("support".to_string())
        );
    }
}
