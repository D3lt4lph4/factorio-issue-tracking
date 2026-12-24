//! The ore: the open work items on no line that no line spilled, grouped by where their projects are.

use std::collections::BTreeMap;

use serde::Serialize;
use ts_rs::TS;

use crate::item_position::ItemPosition;
use crate::path_below::path_below;
use crate::positioned_factory::PositionedFactory;
use crate::stray_item::{StrayItem, stray_items};
use crate::work_item_with_history::WorkItemWithHistory;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct OrePatch {
    /// The subgroup or project directly inside a read group (`mobile`, `roadmap`), or the full path of a project inside none.
    pub name: String,
    pub work_item_count: u32,
    /// The longest untouched first.
    pub stray_items: Vec<StrayItem>,
}

/// `acme/product/mobile/app` read through the group `acme/product` gives `mobile`; a project inside no group gives its full path.
/// The deepest group wins.
fn patch_name<'a>(group_paths: &[String], project_path: &'a str) -> &'a str {
    group_paths
        .iter()
        .filter_map(|group_path| path_below(group_path, project_path))
        .min_by_key(|path_in_group| path_in_group.len())
        .and_then(|path_in_group| path_in_group.split('/').next())
        .unwrap_or(project_path)
}

/// The patches of the floor; none when the configuration shows no ore.
pub fn ore_patches(positioned_factory: &PositionedFactory) -> Vec<OrePatch> {
    if !positioned_factory.factory.ore {
        return Vec::new();
    }
    let ore_with_history = positioned_factory
        .positioned_work_items
        .iter()
        .filter(|positioned_work_item| {
            positioned_work_item.open_item_position() == Some(ItemPosition::OffFloor)
                && positioned_work_item.spilled_from_line_index.is_none()
        })
        .map(|positioned_work_item| &positioned_work_item.work_item_with_history)
        .collect();
    patches_of_ore(&positioned_factory.factory.gitlab.groups, ore_with_history)
}

/// The largest patch first, then by name. `group_paths` are those of the groups the sync reads, for example
/// `["acme/product"]`; `ore_with_history` holds the open work items on no line that no line spilled.
fn patches_of_ore(
    group_paths: &[String],
    ore_with_history: Vec<&WorkItemWithHistory>,
) -> Vec<OrePatch> {
    let mut work_items_per_patch_name: BTreeMap<&str, Vec<&WorkItemWithHistory>> = BTreeMap::new();
    for work_item_with_history in ore_with_history {
        let project_path = &work_item_with_history.work_item.project_path;
        work_items_per_patch_name
            .entry(patch_name(group_paths, project_path))
            .or_default()
            .push(work_item_with_history);
    }
    let mut ore_patches: Vec<OrePatch> = work_items_per_patch_name
        .into_iter()
        .map(|(patch_name, work_items_with_history)| OrePatch {
            name: patch_name.to_string(),
            work_item_count: work_items_with_history.len() as u32,
            stray_items: stray_items(work_items_with_history),
        })
        .collect();
    // Stable: equal counts stay in name order.
    ore_patches.sort_by_key(|ore_patch| std::cmp::Reverse(ore_patch.work_item_count));
    ore_patches
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::floor_snapshot::FloorSnapshot;
    use crate::floor_snapshot_fixtures::{categorised, closed, snapshot_of};
    use crate::test_fixtures::{december, without_history, work_item};
    use factory_domain::work_item::WorkItem;

    fn names_and_counts(patches: &[OrePatch]) -> Vec<(&str, u32)> {
        patches
            .iter()
            .map(|patch| (patch.name.as_str(), patch.work_item_count))
            .collect()
    }

    fn in_project(id: i64, project_path: &str) -> WorkItem {
        let mut work_item = work_item(id, &["cat::support"]);
        work_item.project_path = project_path.to_string();
        work_item
    }

    fn read_groups() -> Vec<String> {
        vec!["acme/product".to_string()]
    }

    fn patches_of(ore: &[WorkItem]) -> Vec<OrePatch> {
        let ore_with_history: Vec<WorkItemWithHistory> = ore.iter().map(without_history).collect();
        patches_of_ore(&read_groups(), ore_with_history.iter().collect())
    }

    #[test]
    fn an_item_is_in_the_patch_of_the_subgroup_of_its_project() {
        let work_items = [
            in_project(1, "acme/product/mobile/app"),
            in_project(2, "acme/product/mobile/docker/app-image"),
        ];
        let patches = patches_of(&work_items);
        assert_eq!(names_and_counts(&patches), vec![("mobile", 2)]);
    }

    #[test]
    fn a_project_directly_in_the_group_is_its_own_patch() {
        let work_item = in_project(1, "acme/product/roadmap");
        let patches = patches_of(&[work_item]);
        assert_eq!(names_and_counts(&patches), vec![("roadmap", 1)]);
    }

    #[test]
    fn a_project_inside_no_read_group_is_a_patch_named_by_its_full_path() {
        let work_items = [
            in_project(1, "other/tools/api"),
            // Only whole path segments count: `acme/products` is not inside `acme/product`.
            in_project(2, "acme/products/app"),
        ];
        let patches = patches_of(&work_items);
        assert_eq!(
            names_and_counts(&patches),
            vec![("acme/products/app", 1), ("other/tools/api", 1)]
        );
    }

    #[test]
    fn the_largest_group_patch_comes_first_then_by_name() {
        let work_items = [
            in_project(1, "acme/product/web/front"),
            in_project(2, "acme/product/roadmap"),
            in_project(3, "acme/product/web/api"),
            in_project(4, "acme/product/mobile/app"),
        ];
        let patches = patches_of(&work_items);
        assert_eq!(
            names_and_counts(&patches),
            vec![("web", 2), ("mobile", 1), ("roadmap", 1)]
        );
    }

    #[test]
    fn a_group_patch_lists_its_items_the_longest_untouched_first() {
        let mut recent = in_project(1, "acme/product/web/front");
        recent.updated_at = december(10);
        let mut old = in_project(2, "acme/product/web/api");
        old.updated_at = december(8);
        let patches = patches_of(&[recent, old]);
        assert_eq!(
            patches[0]
                .stray_items
                .iter()
                .map(|stray_item| stray_item.work_item_id)
                .collect::<Vec<_>>(),
            vec![2, 1]
        );
    }

    #[test]
    fn no_item_gives_no_group_patch() {
        assert!(patches_of(&[]).is_empty());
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

    #[test]
    fn the_ore_is_one_patch_per_subgroup_or_project_of_the_read_group() {
        let mut factory = categorised();
        factory.gitlab.groups = vec!["acme/product".to_string()];
        let in_project = |id: i64, labels: &[&str], project_path: &str| {
            let mut work_item = work_item(id, labels);
            work_item.project_path = project_path.to_string();
            work_item
        };
        let work_items = [
            in_project(1, &["cat::support"], "acme/product/mobile/app"),
            in_project(2, &[], "acme/product/mobile/proxy"),
            in_project(3, &["cat::prospection"], "acme/product/roadmap"),
            // Spilled beside dev: in no patch.
            in_project(4, &["cat::dev"], "acme/product/mobile/app"),
        ];
        let floor = snapshot_of(&factory, &work_items);
        assert_eq!(
            patches(&floor),
            vec![("mobile", vec![1, 2]), ("roadmap", vec![3])]
        );
    }

    fn patches(floor: &FloorSnapshot) -> Vec<(&str, Vec<i64>)> {
        floor
            .ore_patches
            .iter()
            .map(|patch| {
                (
                    patch.name.as_str(),
                    patch
                        .stray_items
                        .iter()
                        .map(|stray_item| stray_item.work_item_id)
                        .collect(),
                )
            })
            .collect()
    }

    #[test]
    fn every_other_open_item_on_no_line_is_ore() {
        let work_items = [
            work_item(1, &["cat::support"]),
            work_item(2, &["cat::support"]),
            work_item(3, &[]),
            work_item(4, &["cat::prospection"]),
            // Spilled, on a line, closed: no ore.
            work_item(5, &["cat::dev"]),
            work_item(6, &["ops::doing"]),
            closed(7, &["cat::support"], 8),
        ];
        let floor = snapshot_of(&categorised(), &work_items);
        assert_eq!(patches(&floor), vec![("group/project", vec![1, 2, 3, 4])]);
        assert_eq!(floor.ore_patches[0].work_item_count, 4);
        // Spilled and ore together.
        assert_eq!(floor.off_floor_work_item_count, 5);
    }

    #[test]
    fn without_the_ore_there_is_no_patch_and_the_off_floor_count_is_unchanged() {
        let mut factory = categorised();
        factory.ore = false;
        let work_items = [work_item(1, &["cat::support"]), work_item(2, &[])];
        let floor = snapshot_of(&factory, &work_items);
        assert!(floor.ore_patches.is_empty());
        assert_eq!(floor.off_floor_work_item_count, 2);
    }
}
