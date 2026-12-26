//! The ore: the open work items on no line that no line spilled, grouped by where their projects are.

use std::collections::BTreeMap;

use serde::Serialize;
use ts_rs::TS;

use crate::path_below::path_below;
use crate::positioned_floor::PositionedFloor;
use crate::stray_work_item::{StrayWorkItem, stray_work_items};
use crate::work_item_position::WorkItemPosition;
use crate::work_item_with_history::WorkItemWithHistory;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct OrePatch {
    /// The subgroup or project directly inside a read group (`mobile`, `roadmap`), or the full path of a project inside none.
    pub name: String,
    pub work_item_count: u32,
    /// The longest untouched first.
    pub stray_work_items: Vec<StrayWorkItem>,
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
pub fn ore_patches(positioned_floor: &PositionedFloor) -> Vec<OrePatch> {
    if positioned_floor
        .floor_configuration
        .ore_factory_name
        .is_none()
    {
        return Vec::new();
    }
    let ore_work_items_with_history: Vec<&WorkItemWithHistory<'_>> = positioned_floor
        .positioned_work_items
        .iter()
        .filter(|positioned_work_item| {
            positioned_work_item.open_work_item_position() == Some(WorkItemPosition::OffFloor)
                && positioned_work_item.spilled_from_line_index.is_none()
        })
        .map(|positioned_work_item| &positioned_work_item.work_item_with_history)
        .collect();
    patches_of_ore(
        &positioned_floor.floor_configuration.gitlab.groups,
        ore_work_items_with_history,
    )
}

/// The largest patch first, then by name. `group_paths` are those of the groups the sync reads, for example
/// `["acme/product"]`; `ore_work_items_with_history` holds the open work items on no line that no line spilled.
fn patches_of_ore(
    group_paths: &[String],
    ore_work_items_with_history: Vec<&WorkItemWithHistory>,
) -> Vec<OrePatch> {
    let mut work_items_with_history_per_patch_name: BTreeMap<&str, Vec<&WorkItemWithHistory>> =
        BTreeMap::new();
    for work_item_with_history in ore_work_items_with_history {
        let project_path: &String = &work_item_with_history.work_item.project_path;
        work_items_with_history_per_patch_name
            .entry(patch_name(group_paths, project_path))
            .or_default()
            .push(work_item_with_history);
    }
    let mut ore_patches: Vec<OrePatch> = work_items_with_history_per_patch_name
        .into_iter()
        .map(|(patch_name, work_items_with_history)| OrePatch {
            name: patch_name.to_string(),
            work_item_count: work_items_with_history.len() as u32,
            stray_work_items: stray_work_items(work_items_with_history),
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
    use crate::test_fixtures::*;
    use factory_domain::floor_configuration::FloorConfiguration;
    use factory_domain::work_item::WorkItem;

    fn names_and_counts(ore_patches: &[OrePatch]) -> Vec<(&str, u32)> {
        ore_patches
            .iter()
            .map(|ore_patch| (ore_patch.name.as_str(), ore_patch.work_item_count))
            .collect()
    }

    fn in_project(work_item_id: i64, project_path: &str) -> WorkItem {
        work_item(work_item_id)
            .labelled(&["cat::support"])
            .in_project(project_path)
    }

    fn read_groups() -> Vec<String> {
        vec!["acme/product".to_string()]
    }

    fn patches_of(ore_work_items: &[WorkItem]) -> Vec<OrePatch> {
        let ore_work_items_with_history: Vec<WorkItemWithHistory> =
            ore_work_items.iter().map(without_history).collect();
        patches_of_ore(&read_groups(), ore_work_items_with_history.iter().collect())
    }

    #[test]
    fn a_work_item_is_in_the_patch_of_the_subgroup_of_its_project() {
        let work_items: [WorkItem; 2] = [
            in_project(1, "acme/product/mobile/app"),
            in_project(2, "acme/product/mobile/docker/app-image"),
        ];
        let ore_patches: Vec<OrePatch> = patches_of(&work_items);
        assert_eq!(names_and_counts(&ore_patches), vec![("mobile", 2)]);
    }

    #[test]
    fn a_project_directly_in_the_group_is_its_own_patch() {
        let work_item: WorkItem = in_project(1, "acme/product/roadmap");
        let ore_patches: Vec<OrePatch> = patches_of(&[work_item]);
        assert_eq!(names_and_counts(&ore_patches), vec![("roadmap", 1)]);
    }

    #[test]
    fn a_project_inside_no_read_group_is_a_patch_named_by_its_full_path() {
        let work_items: [WorkItem; 2] = [
            in_project(1, "other/tools/api"),
            // Only whole path segments count: `acme/products` is not inside `acme/product`.
            in_project(2, "acme/products/app"),
        ];
        let ore_patches: Vec<OrePatch> = patches_of(&work_items);
        assert_eq!(
            names_and_counts(&ore_patches),
            vec![("acme/products/app", 1), ("other/tools/api", 1)]
        );
    }

    #[test]
    fn the_largest_group_patch_comes_first_then_by_name() {
        let work_items: [WorkItem; 4] = [
            in_project(1, "acme/product/web/front"),
            in_project(2, "acme/product/roadmap"),
            in_project(3, "acme/product/web/api"),
            in_project(4, "acme/product/mobile/app"),
        ];
        let ore_patches: Vec<OrePatch> = patches_of(&work_items);
        assert_eq!(
            names_and_counts(&ore_patches),
            vec![("web", 2), ("mobile", 1), ("roadmap", 1)]
        );
    }

    #[test]
    fn a_group_patch_lists_its_work_items_the_longest_untouched_first() {
        let recent: WorkItem =
            in_project(1, "acme/product/web/front").last_touched_on(december(10));
        let old: WorkItem = in_project(2, "acme/product/web/api").last_touched_on(december(8));
        let ore_patches: Vec<OrePatch> = patches_of(&[recent, old]);
        assert_eq!(work_item_ids(&ore_patches[0].stray_work_items), vec![2, 1]);
    }

    #[test]
    fn no_work_item_gives_no_group_patch() {
        assert!(patches_of(&[]).is_empty());
    }

    #[test]
    fn a_read_group_does_not_contain_the_project_of_that_very_path() {
        // The full path names the patch, as for a project inside no read group.
        assert_eq!(patch_name(&read_groups(), "acme/product"), "acme/product");
    }

    #[test]
    fn a_project_at_the_path_of_a_read_group_is_named_from_the_group_around_it() {
        let groups: [String; 2] = ["acme".to_string(), "acme/product".to_string()];
        assert_eq!(patch_name(&groups, "acme/product"), "product");
    }

    #[test]
    fn the_ore_is_one_patch_per_subgroup_or_project_of_the_read_group() {
        let mut floor_configuration: FloorConfiguration = floor_configuration_with_categories();
        floor_configuration.gitlab.groups = vec!["acme/product".to_string()];
        let work_items: [WorkItem; 4] = [
            work_item(1)
                .labelled(&["cat::support"])
                .in_project("acme/product/mobile/app"),
            work_item(2).in_project("acme/product/mobile/proxy"),
            work_item(3)
                .labelled(&["cat::prospection"])
                .in_project("acme/product/roadmap"),
            // Spilled beside dev: in no patch.
            work_item(4)
                .labelled(&["cat::dev"])
                .in_project("acme/product/mobile/app"),
        ];
        let floor_snapshot: FloorSnapshot =
            floor_snapshot_of(&floor_configuration, &synced_work_items(&work_items));
        assert_eq!(
            work_item_ids_per_patch(&floor_snapshot),
            vec![("mobile", vec![1, 2]), ("roadmap", vec![3])]
        );
    }

    fn work_item_ids_per_patch(floor_snapshot: &FloorSnapshot) -> Vec<(&str, Vec<i64>)> {
        floor_snapshot
            .ore_patches
            .iter()
            .map(|ore_patch| {
                (
                    ore_patch.name.as_str(),
                    work_item_ids(&ore_patch.stray_work_items),
                )
            })
            .collect()
    }

    #[test]
    fn every_other_open_work_item_on_no_line_is_ore() {
        let work_items: [WorkItem; 7] = [
            work_item(1).labelled(&["cat::support"]),
            work_item(2).labelled(&["cat::support"]),
            work_item(3),
            work_item(4).labelled(&["cat::prospection"]),
            // Spilled, on a line, closed: no ore.
            work_item(5).labelled(&["cat::dev"]),
            work_item(6).labelled(&["ops::doing"]),
            work_item(7)
                .labelled(&["cat::support"])
                .closed_on(december(8)),
        ];
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &floor_configuration_with_categories(),
            &synced_work_items(&work_items),
        );
        assert_eq!(
            work_item_ids_per_patch(&floor_snapshot),
            vec![("group/project", vec![1, 2, 3, 4])]
        );
        assert_eq!(floor_snapshot.ore_patches[0].work_item_count, 4);
        // Spilled and ore together.
        assert_eq!(floor_snapshot.off_floor_work_item_count, 5);
    }

    /// Two work items on no line, on a floor that does not show the ore.
    fn floor_without_ore() -> FloorSnapshot {
        let floor_configuration: FloorConfiguration = FloorConfiguration {
            ore_factory_name: None,
            ..floor_configuration_with_categories()
        };
        let work_items: [WorkItem; 2] = [work_item(1).labelled(&["cat::support"]), work_item(2)];
        floor_snapshot_of(&floor_configuration, &synced_work_items(&work_items))
    }

    #[test]
    fn a_floor_without_the_ore_shows_no_patch() {
        assert!(floor_without_ore().ore_patches.is_empty());
    }

    #[test]
    fn a_floor_without_the_ore_still_counts_the_work_items_on_no_line() {
        assert_eq!(floor_without_ore().off_floor_work_item_count, 2);
    }
}
