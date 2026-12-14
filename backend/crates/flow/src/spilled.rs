//! Which line an open work item on no line fell off: the first line, in file order, whose category label it carries.

use factory_domain::factory::Factory;
use factory_domain::work_item::WorkItem;

/// Asked only for open items carrying no step, storage or exit label. `None`: no line claims the item, it is ore.
pub fn spilled_from_line(factory: &Factory, item: &WorkItem) -> Option<usize> {
    factory.lines.iter().position(|line| {
        line.category
            .as_ref()
            .is_some_and(|category| item.labels.contains(category))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{ends, factory, feeds, line, step, with_category, work_item};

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
}
