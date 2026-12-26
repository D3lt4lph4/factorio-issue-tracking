// What the feature cards count: the open work items of a feature beside its released ones, and those belonging to no feature.
import type { FeatureProgress } from "../api/generated/FeatureProgress";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { openWorkItems } from "../floor/openWorkItems";
import type { FilteredWorkItem } from "../floor/dimming";

/** The count line of a feature card, for example "9 open · 3 of 12 released". */
export function cardProgress(featureProgress: FeatureProgress): string {
  return `${featureProgress.open_work_item_count} open · ${featureProgress.released_work_item_count} of ${featureProgress.released_work_item_count + featureProgress.open_work_item_count} released`;
}

/** How many open work items belong to no feature. */
export function openWorkItemCountWithoutFeature(floorSnapshot: FloorSnapshot): number {
  return openWorkItems(floorSnapshot).filter((workItem: FilteredWorkItem): boolean => workItem.feature_ids.length === 0).length;
}
