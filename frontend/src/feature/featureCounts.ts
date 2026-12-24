// What the feature cards count: the open work items of a feature beside its released ones, and those belonging to no feature.
import type { FeatureProgress } from "../api/generated/FeatureProgress";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { openWorkItems } from "../floor/openWorkItems";

/** The count line of a feature card, for example "9 open · 3 of 12 released". */
export function cardProgress(featureProgress: FeatureProgress): string {
  return `${featureProgress.open} open · ${featureProgress.released} of ${featureProgress.released + featureProgress.open} released`;
}

/** How many open work items belong to no feature. */
export function openWorkItemCountWithoutFeature(floorSnapshot: FloorSnapshot): number {
  return openWorkItems(floorSnapshot).filter((item) => item.features.length === 0).length;
}
