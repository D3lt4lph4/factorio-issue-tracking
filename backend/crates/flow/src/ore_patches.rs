//! The ore: the open work items on no line that no line spilled, grouped into one patch per label of the configured prefix.

use std::collections::BTreeMap;

use factory_domain::ore_source::OreSource;
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::stray_item::{StrayItem, stray_items};

/// The name of the patch of the items carrying no label of the prefix.
const UNLABELLED: &str = "No category";

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct OrePatch {
    /// The label without the prefix (`support` for `cat::support`), or `No category`.
    pub name: String,
    pub count: u32,
    /// The longest untouched first.
    pub items: Vec<StrayItem>,
}

/// `items` are the open work items on no line that no line spilled. An item carrying several labels of the prefix
/// is in the patch of the first in alphabetical order. The largest patch comes first, then by name.
pub fn ore_patches(source: &OreSource, items: Vec<&WorkItem>) -> Vec<OrePatch> {
    let mut by_name: BTreeMap<&str, Vec<&WorkItem>> = BTreeMap::new();
    for item in items {
        let name = item
            .labels
            .iter()
            .filter_map(|label| label.strip_prefix(source.prefix.as_str()))
            .filter(|name| !name.is_empty())
            .min()
            .unwrap_or(UNLABELLED);
        by_name.entry(name).or_default().push(item);
    }
    let mut patches: Vec<OrePatch> = by_name
        .into_iter()
        .map(|(name, items)| OrePatch {
            name: name.to_string(),
            count: items.len() as u32,
            items: stray_items(items),
        })
        .collect();
    // Stable: equal counts stay in name order.
    patches.sort_by_key(|patch| std::cmp::Reverse(patch.count));
    patches
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{at, work_item};

    fn by_category() -> OreSource {
        OreSource {
            prefix: "cat::".to_string(),
        }
    }

    fn names_and_counts(patches: &[OrePatch]) -> Vec<(&str, u32)> {
        patches
            .iter()
            .map(|patch| (patch.name.as_str(), patch.count))
            .collect()
    }

    #[test]
    fn an_item_is_in_the_patch_named_after_its_label_without_the_prefix() {
        let item = work_item(1, &["cat::support", "priority::1"]);
        let patches = ore_patches(&by_category(), vec![&item]);
        assert_eq!(names_and_counts(&patches), vec![("support", 1)]);
        assert_eq!(patches[0].items[0].work_item_id, 1);
    }

    #[test]
    fn an_item_without_a_label_of_the_prefix_is_in_the_patch_no_category() {
        let items = [work_item(1, &[]), work_item(2, &["priority::1", "cat::"])];
        let patches = ore_patches(&by_category(), items.iter().collect());
        assert_eq!(names_and_counts(&patches), vec![("No category", 2)]);
    }

    #[test]
    fn the_largest_patch_comes_first_then_by_name() {
        let items = [
            work_item(1, &["cat::support"]),
            work_item(2, &["cat::prospection"]),
            work_item(3, &["cat::support"]),
            work_item(4, &["cat::dag"]),
        ];
        let patches = ore_patches(&by_category(), items.iter().collect());
        assert_eq!(
            names_and_counts(&patches),
            vec![("support", 2), ("dag", 1), ("prospection", 1)]
        );
    }

    #[test]
    fn a_patch_lists_its_items_the_longest_untouched_first() {
        let mut recent = work_item(1, &["cat::support"]);
        recent.updated_at = at(10, 0);
        let mut old = work_item(2, &["cat::support"]);
        old.updated_at = at(8, 0);
        let patches = ore_patches(&by_category(), vec![&recent, &old]);
        assert_eq!(
            patches[0]
                .items
                .iter()
                .map(|item| item.work_item_id)
                .collect::<Vec<_>>(),
            vec![2, 1]
        );
    }

    #[test]
    fn an_item_carrying_two_labels_of_the_prefix_is_in_one_patch() {
        let item = work_item(1, &["cat::support", "cat::dag"]);
        let patches = ore_patches(&by_category(), vec![&item]);
        assert_eq!(names_and_counts(&patches), vec![("dag", 1)]);
    }

    #[test]
    fn nothing_gives_no_patch() {
        assert!(ore_patches(&by_category(), vec![]).is_empty());
    }
}
