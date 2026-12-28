//! The ore: the open work items that no line holds, grouped by where their projects are.

pub mod ore_work_item;

use crate::computed::place_of_work_item::positioned_work_item::PositionedWorkItem;
use std::collections::BTreeMap;

use serde::Serialize;
use ts_rs::TS;

use crate::computed::ore_patches::ore_work_item::{OreWorkItem, ore_work_item};
use crate::computed::place_of_work_item::path_below::path_below;
use crate::computed::place_of_work_item::positioned_floor::PositionedFloor;
use crate::computed::place_of_work_item::stray_work_item::longest_untouched_first;

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct OrePatch {
    /// The subgroup or project directly inside a read group (`mobile`, `roadmap`), or the full path of a project inside none.
    pub name: String,
    pub work_item_count: u32,
    /// The longest untouched first.
    pub ore_work_items: Vec<OreWorkItem>,
}

/// `acme/product/mobile/app` read through the group `acme/product` gives `mobile`; a project inside no group gives its full path.
/// The deepest group wins.
fn patch_name<'a>(group_paths: &[String], project_path: &'a str) -> &'a str {
    group_paths
        .iter()
        .filter_map(|group_path: &String| path_below(group_path, project_path))
        .min_by_key(|path_in_group: &&str| path_in_group.len())
        .and_then(|path_in_group: &str| path_in_group.split('/').next())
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
    let ore_work_items: Vec<OreWorkItem> = positioned_floor
        .positioned_work_items
        .iter()
        .filter_map(|positioned_work_item: &PositionedWorkItem| ore_work_item(positioned_work_item))
        .collect();
    patches_of_ore(
        &positioned_floor.floor_configuration.gitlab.groups,
        ore_work_items,
    )
}

/// The largest patch first, then by name. `group_paths` are those of the groups the sync reads, for example
/// `["acme/product"]`.
fn patches_of_ore(group_paths: &[String], ore_work_items: Vec<OreWorkItem>) -> Vec<OrePatch> {
    let mut ore_work_items_per_patch_name: BTreeMap<String, Vec<OreWorkItem>> = BTreeMap::new();
    for ore_work_item in ore_work_items {
        let project_path: &str = &ore_work_item.stray_work_item.project_path;
        ore_work_items_per_patch_name
            .entry(patch_name(group_paths, project_path).to_string())
            .or_default()
            .push(ore_work_item);
    }
    let mut ore_patches: Vec<OrePatch> = ore_work_items_per_patch_name
        .into_iter()
        .map(
            |(patch_name, mut ore_work_items): (String, Vec<OreWorkItem>)| {
                ore_work_items.sort_by_key(|ore_work_item: &OreWorkItem| {
                    longest_untouched_first(&ore_work_item.stray_work_item)
                });
                OrePatch {
                    name: patch_name,
                    work_item_count: ore_work_items.len() as u32,
                    ore_work_items,
                }
            },
        )
        .collect();
    // Stable: equal counts stay in name order.
    ore_patches.sort_by_key(|ore_patch: &OrePatch| std::cmp::Reverse(ore_patch.work_item_count));
    ore_patches
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregates::synced_work_item::work_item::WorkItem;
    use crate::computed::floor_plan::FloorConfiguration;
    use crate::computed::line_of_work_item::no_line_reason::NoLineReason;
    use crate::computed::served_floor::floor_snapshot::FloorSnapshot;
    use crate::label::Label;
    use crate::test_fixtures::*;

    fn names_and_counts(ore_patches: &[OrePatch]) -> Vec<(&str, u32)> {
        ore_patches
            .iter()
            .map(|ore_patch: &OrePatch| (ore_patch.name.as_str(), ore_patch.work_item_count))
            .collect()
    }

    fn read_groups() -> Vec<String> {
        vec!["acme/product".to_string()]
    }

    /// The patches of these work items, read through `read_groups`: they carry no main label, so all are ore.
    fn patches_of(work_items: &[WorkItem]) -> Vec<OrePatch> {
        let mut floor_configuration: FloorConfiguration = floor_configuration_with_ore();
        floor_configuration.gitlab.groups = read_groups();
        floor_snapshot_of(&floor_configuration, &synced_floor_of(work_items)).ore_patches
    }

    #[test]
    fn a_work_item_is_in_the_patch_of_the_subgroup_of_its_project() {
        let ore_patches: Vec<OrePatch> = patches_of(&[
            any_work_item().in_project("acme/product/mobile/app"),
            any_work_item().in_project("acme/product/mobile/docker/app-image"),
        ]);
        assert_eq!(names_and_counts(&ore_patches), vec![("mobile", 2)]);
    }

    #[test]
    fn a_project_directly_in_the_group_is_its_own_patch() {
        let ore_patches: Vec<OrePatch> =
            patches_of(&[any_work_item().in_project("acme/product/roadmap")]);
        assert_eq!(names_and_counts(&ore_patches), vec![("roadmap", 1)]);
    }

    #[test]
    fn a_project_inside_no_read_group_is_a_patch_named_by_its_full_path() {
        let ore_patches: Vec<OrePatch> =
            patches_of(&[any_work_item().in_project("other/tools/api")]);
        assert_eq!(names_and_counts(&ore_patches), vec![("other/tools/api", 1)]);
    }

    #[test]
    fn a_project_whose_path_only_starts_with_the_letters_of_a_read_group_is_not_inside_it() {
        let ore_patches: Vec<OrePatch> =
            patches_of(&[any_work_item().in_project("acme/products/app")]);
        assert_eq!(
            names_and_counts(&ore_patches),
            vec![("acme/products/app", 1)]
        );
    }

    #[test]
    fn the_largest_patch_comes_first_then_by_name() {
        let ore_patches: Vec<OrePatch> = patches_of(&[
            any_work_item().in_project("acme/product/web/front"),
            any_work_item().in_project("acme/product/roadmap"),
            any_work_item().in_project("acme/product/web/api"),
            any_work_item().in_project("acme/product/mobile/app"),
        ]);
        assert_eq!(
            names_and_counts(&ore_patches),
            vec![("web", 2), ("mobile", 1), ("roadmap", 1)]
        );
    }

    #[test]
    fn a_patch_lists_its_work_items_the_longest_untouched_first() {
        let work_item_touched_last: WorkItem = any_work_item()
            .in_project("acme/product/web/front")
            .last_touched_on(december(10));
        let longest_untouched_work_item: WorkItem = any_work_item()
            .in_project("acme/product/web/api")
            .last_touched_on(december(8));
        let expected_ids: Vec<i64> =
            vec![longest_untouched_work_item.id, work_item_touched_last.id];
        let ore_patches: Vec<OrePatch> =
            patches_of(&[work_item_touched_last, longest_untouched_work_item]);
        assert_eq!(work_item_ids(&ore_patches[0].ore_work_items), expected_ids);
    }

    #[test]
    fn without_ore_there_is_no_patch() {
        assert!(patches_of(&[]).is_empty());
    }

    #[test]
    fn a_read_group_does_not_contain_the_project_of_that_very_path() {
        // The full path names the patch, as for a project inside no read group.
        assert_eq!(patch_name(&read_groups(), "acme/product"), "acme/product");
    }

    #[test]
    fn a_project_at_the_path_of_a_read_group_is_named_from_the_group_around_it() {
        let nested_groups: [String; 2] = ["acme".to_string(), "acme/product".to_string()];
        assert_eq!(patch_name(&nested_groups, "acme/product"), "product");
    }

    fn work_item_ids_per_patch(floor_snapshot: &FloorSnapshot) -> Vec<(&str, Vec<i64>)> {
        floor_snapshot
            .ore_patches
            .iter()
            .map(|ore_patch: &OrePatch| {
                (
                    ore_patch.name.as_str(),
                    work_item_ids(&ore_patch.ore_work_items),
                )
            })
            .collect()
    }

    #[test]
    fn the_ore_is_one_patch_per_subgroup_or_project_of_the_read_group() {
        const OF_MOBILE_APP_ID: i64 = 1;
        const OF_MOBILE_PROXY_ID: i64 = 2;
        const OF_ROADMAP_ID: i64 = 3;

        let mut floor_configuration: FloorConfiguration = floor_configuration_with_ore();
        floor_configuration.gitlab.groups = read_groups();
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &floor_configuration,
            &synced_floor_of(&[
                work_item(OF_MOBILE_APP_ID).in_project("acme/product/mobile/app"),
                work_item(OF_MOBILE_PROXY_ID).in_project("acme/product/mobile/proxy"),
                work_item(OF_ROADMAP_ID).in_project("acme/product/roadmap"),
            ]),
        );
        assert_eq!(
            work_item_ids_per_patch(&floor_snapshot),
            vec![
                ("mobile", vec![OF_MOBILE_APP_ID, OF_MOBILE_PROXY_ID]),
                ("roadmap", vec![OF_ROADMAP_ID])
            ]
        );
    }

    #[test]
    fn only_the_open_work_items_that_no_line_holds_are_ore() {
        const WITHOUT_LABEL_ID: i64 = 1;
        const OF_NO_MAIN_LABEL_ID: i64 = 2;
        const SPILLED_ID: i64 = 3;
        const ON_LINE_ID: i64 = 4;
        const CLOSED_ID: i64 = 5;

        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &floor_configuration_with_ore(),
            &synced_floor_of(&[
                work_item(WITHOUT_LABEL_ID),
                work_item(OF_NO_MAIN_LABEL_ID).labelled(&["cat::support"]),
                work_item(SPILLED_ID).labelled(&["cat::dev"]),
                work_item(ON_LINE_ID).labelled(&["cat::ops", "ops::doing"]),
                work_item(CLOSED_ID)
                    .labelled(&["cat::support"])
                    .closed_on(december(8)),
            ]),
        );
        let ore_work_item_ids: Vec<i64> = floor_snapshot
            .ore_patches
            .iter()
            .flat_map(|ore_patch: &OrePatch| work_item_ids(&ore_patch.ore_work_items))
            .collect();
        assert_eq!(
            ore_work_item_ids,
            vec![WITHOUT_LABEL_ID, OF_NO_MAIN_LABEL_ID]
        );
    }

    /// Why the only work item of the ore is on no line, on the floor of that configuration.
    fn reason_of_ore(floor_configuration: FloorConfiguration, work_item: WorkItem) -> NoLineReason {
        let floor_configuration_with_ore: FloorConfiguration = FloorConfiguration {
            ore_factory_name: Some("Main".to_string()),
            ..floor_configuration
        };
        let floor_snapshot: FloorSnapshot = floor_snapshot_of(
            &floor_configuration_with_ore,
            &synced_floor_of(&[work_item]),
        );
        floor_snapshot.ore_patches[0].ore_work_items[0]
            .no_line_reason
            .clone()
    }

    #[test]
    fn a_work_item_of_the_ore_with_only_a_step_label_tells_that_it_has_no_main_label() {
        assert_eq!(
            reason_of_ore(
                spec_and_dev_floor_configuration(),
                any_work_item().labelled(&["dev::doing"])
            ),
            NoLineReason::NoMainLabel
        );
    }

    #[test]
    fn a_work_item_of_the_ore_with_two_main_labels_without_priority_names_both() {
        assert_eq!(
            reason_of_ore(
                spec_and_dev_floor_configuration(),
                any_work_item().labelled(&["cat::dev", "cat::spec", "dev::doing"])
            ),
            NoLineReason::MainLabelsWithoutPriority {
                main_labels: vec![Label::from("cat::spec"), Label::from("cat::dev")]
            }
        );
    }

    #[test]
    fn a_work_item_of_the_ore_that_no_line_of_its_main_label_takes_names_that_label() {
        let floor_configuration: FloorConfiguration = floor_configuration(vec![
            line("mails")
                .of_main_label("cat::support")
                .only_for_emails(),
        ]);
        assert_eq!(
            reason_of_ore(
                floor_configuration,
                any_work_item().labelled(&["cat::support"])
            ),
            NoLineReason::NotTakenByLinesOfMainLabel {
                main_label: Label::from("cat::support")
            }
        );
    }

    #[test]
    fn a_work_item_of_the_ore_is_served_as_a_stray_with_its_reason() {
        let ore_patches: Vec<OrePatch> =
            patches_of(&[any_work_item().in_project("acme/product/roadmap")]);
        let ore_work_item: serde_json::Value =
            serde_json::to_value(&ore_patches[0].ore_work_items[0]).unwrap();
        assert_eq!(ore_work_item["project_path"], "acme/product/roadmap");
        assert_eq!(
            ore_work_item["no_line_reason"],
            serde_json::json!({ "kind": "no_main_label" })
        );
    }

    /// Two work items on no line, on a floor that does not show the ore.
    fn floor_without_ore() -> FloorSnapshot {
        let floor_configuration: FloorConfiguration = FloorConfiguration {
            ore_factory_name: None,
            ..floor_configuration_with_ore()
        };
        floor_snapshot_of(
            &floor_configuration,
            &synced_floor_of(&[any_work_item(), any_work_item()]),
        )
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
