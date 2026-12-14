//! Whether a work item on a line lacks the label the line says all its items carry.

use factory_domain::work_item::WorkItem;

use crate::item_warnings::ItemWarning;

/// `category` is the line's category label, for example `cat::dev`; a line that names none never warns.
pub fn missing_category(item: &WorkItem, category: Option<&str>) -> Option<ItemWarning> {
    let category = category?;
    (!item.labels.iter().any(|label| label == category)).then(|| ItemWarning::NoCategory {
        label: category.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::work_item;

    #[test]
    fn an_item_without_the_category_of_its_line_is_warned() {
        let item = work_item(1, &["dev::doing"]);
        assert_eq!(
            missing_category(&item, Some("cat::dev")),
            Some(ItemWarning::NoCategory {
                label: "cat::dev".to_string()
            })
        );
    }

    #[test]
    fn an_item_carrying_the_category_is_not() {
        let item = work_item(1, &["dev::doing", "cat::dev"]);
        assert_eq!(missing_category(&item, Some("cat::dev")), None);
    }

    #[test]
    fn a_line_without_a_category_never_warns() {
        assert_eq!(missing_category(&work_item(1, &["dev::doing"]), None), None);
    }
}
