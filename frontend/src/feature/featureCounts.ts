// What the feature cards count: the open work items of a feature beside its released ones, and those belonging to no feature.
import type { FeatureProgress } from "../api/generated/FeatureProgress";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";

/** The count line of a feature card, for example "9 open · 3 of 12 released". */
export function cardProgress(feature: FeatureProgress): string {
  return `${feature.open} open · ${feature.released} of ${feature.released + feature.open} released`;
}

/** How many open work items belong to no feature: at the stations, in the storages, parked, spilled and ore. */
export function openWithoutFeature(snapshot: FloorSnapshot): number {
  const items: { features: number[] }[] = [
    ...snapshot.lines.flatMap((line) => [
      ...line.stations.flatMap((station) => station.items),
      ...(line.storage?.items ?? []),
      ...line.parked.flatMap((tank) => tank.items),
      ...line.spilled,
    ]),
    ...snapshot.ore.flatMap((patch) => patch.items),
  ];
  return items.filter((item) => item.features.length === 0).length;
}
