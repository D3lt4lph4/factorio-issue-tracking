//! The ore: the open work items on no line that no line spilled, grouped by where their projects are.

use std::collections::{BTreeMap, HashMap};

use factory_domain::client::Client;
use factory_domain::work_item::WorkItem;
use serde::Serialize;
use ts_rs::TS;

use crate::stray_item::{StrayItem, stray_items};

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct OrePatch {
    /// The subgroup or project directly inside a read group (`mobile`, `roadmap`), or the full path of a project inside none.
    pub name: String,
    pub count: u32,
    /// The longest untouched first.
    pub items: Vec<StrayItem>,
}

/// `acme/product/mobile/app` read through the group `acme/product` gives `mobile`; a project inside no group gives its full path.
/// Only whole path segments count, and the deepest group wins.
fn patch_name<'a>(groups: &[String], project_path: &'a str) -> &'a str {
    groups
        .iter()
        .filter_map(|group| project_path.strip_prefix(group.as_str())?.strip_prefix('/'))
        .min_by_key(|below| below.len())
        .and_then(|below| below.split('/').next())
        .unwrap_or(project_path)
}

/// The ore grouped by where the projects are: one patch per subgroup or project directly inside a configured group.
/// `groups` are the full paths of the groups the sync reads, for example `["acme/product"]`. `items` are the open work
/// items on no line that no line spilled. An item of the project `acme/product/mobile/app` is in the patch `mobile`,
/// one of `acme/product/roadmap` in the patch `roadmap`, and one of a project inside no configured group in the patch
/// named by its full path. The largest patch comes first, then by name.
/// `features` maps the id of a work item to the ids of the features it belongs to, for example `{12: [7, 9]}`.
/// `clients` are the clients of the configuration, among which the client of each item is looked for.
pub fn ore_by_group(
    groups: &[String],
    items: Vec<&WorkItem>,
    features: &HashMap<i64, Vec<i64>>,
    clients: &[Client],
) -> Vec<OrePatch> {
    let mut by_name: BTreeMap<&str, Vec<&WorkItem>> = BTreeMap::new();
    for item in items {
        by_name
            .entry(patch_name(groups, &item.project_path))
            .or_default()
            .push(item);
    }
    let mut patches: Vec<OrePatch> = by_name
        .into_iter()
        .map(|(name, items)| OrePatch {
            name: name.to_string(),
            count: items.len() as u32,
            items: stray_items(items, features, clients),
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

    fn names_and_counts(patches: &[OrePatch]) -> Vec<(&str, u32)> {
        patches
            .iter()
            .map(|patch| (patch.name.as_str(), patch.count))
            .collect()
    }

    fn in_project(id: i64, project_path: &str) -> WorkItem {
        let mut item = work_item(id, &["cat::support"]);
        item.project_path = project_path.to_string();
        item
    }

    fn read_groups() -> Vec<String> {
        vec!["acme/product".to_string()]
    }

    #[test]
    fn an_item_is_in_the_patch_of_the_subgroup_of_its_project() {
        let items = [
            in_project(1, "acme/product/mobile/app"),
            in_project(2, "acme/product/mobile/docker/app-image"),
        ];
        let patches = ore_by_group(&read_groups(), items.iter().collect(), &HashMap::new(), &[]);
        assert_eq!(names_and_counts(&patches), vec![("mobile", 2)]);
    }

    #[test]
    fn a_project_directly_in_the_group_is_its_own_patch() {
        let item = in_project(1, "acme/product/roadmap");
        let patches = ore_by_group(&read_groups(), vec![&item], &HashMap::new(), &[]);
        assert_eq!(names_and_counts(&patches), vec![("roadmap", 1)]);
    }

    #[test]
    fn a_project_inside_no_read_group_is_a_patch_named_by_its_full_path() {
        let items = [
            in_project(1, "other/tools/api"),
            // Only whole path segments count: `acme/products` is not inside `acme/product`.
            in_project(2, "acme/products/app"),
        ];
        let patches = ore_by_group(&read_groups(), items.iter().collect(), &HashMap::new(), &[]);
        assert_eq!(
            names_and_counts(&patches),
            vec![("acme/products/app", 1), ("other/tools/api", 1)]
        );
    }

    #[test]
    fn the_largest_group_patch_comes_first_then_by_name() {
        let items = [
            in_project(1, "acme/product/web/front"),
            in_project(2, "acme/product/roadmap"),
            in_project(3, "acme/product/web/api"),
            in_project(4, "acme/product/mobile/app"),
        ];
        let patches = ore_by_group(&read_groups(), items.iter().collect(), &HashMap::new(), &[]);
        assert_eq!(
            names_and_counts(&patches),
            vec![("web", 2), ("mobile", 1), ("roadmap", 1)]
        );
    }

    #[test]
    fn a_group_patch_lists_its_items_the_longest_untouched_first() {
        let mut recent = in_project(1, "acme/product/web/front");
        recent.updated_at = at(10, 0);
        let mut old = in_project(2, "acme/product/web/api");
        old.updated_at = at(8, 0);
        let patches = ore_by_group(&read_groups(), vec![&recent, &old], &HashMap::new(), &[]);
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
    fn no_item_gives_no_group_patch() {
        assert!(ore_by_group(&read_groups(), vec![], &HashMap::new(), &[]).is_empty());
    }

    #[test]
    fn a_read_group_does_not_contain_the_project_of_that_very_path() {
        // The full path names the patch, as for a project inside no read group.
        assert_eq!(patch_name(&read_groups(), "acme/product"), "acme/product");
    }

    #[test]
    fn a_project_at_the_path_of_a_read_group_is_named_from_the_group_around_it() {
        let groups = ["acme".to_string(), "acme/product".to_string()];
        assert_eq!(patch_name(&groups, "acme/product"), "product");
    }
}
