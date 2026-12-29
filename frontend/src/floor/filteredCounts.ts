// The counts the floor shows while a filter is on: how many work items of a station, a storage, a parked tank, spilled items, an ore patch
// or a rocket match the selected feature, client and team member, and the totals of the sentence beside the legend.
import type { Client } from "../api/generated/Client";
import type { FeatureProgress } from "../api/generated/FeatureProgress";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { Silo } from "../api/generated/Silo";
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import { ClientChoiceKind } from "./ClientChoiceKind";
import { FeatureChoiceKind } from "./FeatureChoiceKind";
import { type ClientChoice, type FeatureChoice, type FilteredWorkItem, filtersActive, type WorkItemFilters, matchesFilters } from "./dimming";
import { openWorkItems } from "./openWorkItems";
import type { RocketWorkItem } from "../api/generated/RocketWorkItem";
import type { LineFloor } from "../api/generated/LineFloor";
import type { ParkedFloor } from "../api/generated/ParkedFloor";
import type { OrePatch } from "../api/generated/OrePatch";
import type { OreWorkItem } from "../api/generated/OreWorkItem";

/** How many of the items match the filters; null when no filter is on. */
export function matchedWorkItemCount(filteredWorkItems: FilteredWorkItem[], workItemFilters: WorkItemFilters): number | null {
  return filtersActive(workItemFilters) ? filteredWorkItems.filter((filteredWorkItem: FilteredWorkItem): boolean => matchesFilters(filteredWorkItem, workItemFilters)).length : null;
}

/**
 * How many work items of the rocket being loaded are assigned to the selected team member; null when none is selected or no rocket
 * is being loaded.
 */
export function matchedLoadingWorkItemCount(silo: Silo, workItemFilters: WorkItemFilters): number | null {
  const teamMember: string | null = workItemFilters.teamMember;
  if (teamMember === null || !silo.loading_rocket) {
    return null;
  }
  // lean: a closed work item does not say which features it belongs to, so the rocket follows the team member only.
  return silo.loading_rocket_work_items.filter((rocketWorkItem: RocketWorkItem): boolean => rocketWorkItem.assignees.includes(teamMember)).length;
}

/** The open work items the sentence beside the legend counts: all of them without a filter, those matching the filters with one. */
export function openWorkItemCounts(floorSnapshot: FloorSnapshot, workItemFilters: WorkItemFilters): Pick<FloorSnapshot, "open_work_item_count" | "parked_work_item_count" | "off_floor_work_item_count"> {
  if (!filtersActive(workItemFilters)) {
    return {
      open_work_item_count: floorSnapshot.open_work_item_count,
      parked_work_item_count: floorSnapshot.parked_work_item_count,
      off_floor_work_item_count: floorSnapshot.off_floor_work_item_count,
    };
  }
  const matchingWorkItemCount = (filteredWorkItems: FilteredWorkItem[]): number => filteredWorkItems.filter((filteredWorkItem: FilteredWorkItem): boolean => matchesFilters(filteredWorkItem, workItemFilters)).length;
  const parkedStrayWorkItems: StrayWorkItem[] = floorSnapshot.line_floors.flatMap((lineFloor: LineFloor): StrayWorkItem[] => lineFloor.parked_tank_floors.flatMap((parkedFloor: ParkedFloor): StrayWorkItem[] => parkedFloor.stray_work_items));
  const strayWorkItems: StrayWorkItem[] = [...floorSnapshot.line_floors.flatMap((lineFloor: LineFloor): StrayWorkItem[] => lineFloor.spilled_work_items), ...floorSnapshot.ore_patches.flatMap((patch: OrePatch): OreWorkItem[] => patch.ore_work_items)];
  return {
    open_work_item_count: matchingWorkItemCount(openWorkItems(floorSnapshot)),
    parked_work_item_count: matchingWorkItemCount(parkedStrayWorkItems),
    off_floor_work_item_count: matchingWorkItemCount(strayWorkItems),
  };
}

/**
 * What the filters are called in the sentence beside the legend: the feature's title or "No epic", the client's name or "Any client",
 * the team member, or several of them; null without a filter. `clients` are the clients of the configuration.
 */
export function filterName(floorSnapshot: FloorSnapshot, clients: Client[], workItemFilters: WorkItemFilters): string | null {
  const filterNames: string[] = [featureFilterName(floorSnapshot, workItemFilters.featureChoice), clientFilterName(clients, workItemFilters.clientChoice), workItemFilters.teamMember].filter(
    (name: string | null): name is string => name !== null,
  );
  return filterNames.length > 0 ? filterNames.join(", ") : null;
}

/** Null without a feature filter, and for a feature the snapshot no longer has. */
function featureFilterName(floorSnapshot: FloorSnapshot, featureChoice: FeatureChoice | null): string | null {
  if (featureChoice === null) {
    return null;
  }
  if (featureChoice.kind === FeatureChoiceKind.None) {
    return "No epic";
  }
  const featureProgress: FeatureProgress | undefined = floorSnapshot.feature_progresses.find((candidate: FeatureProgress): boolean => candidate.feature_id === featureChoice.featureId);
  return featureProgress ? featureProgress.title : null;
}

function clientFilterName(clients: Client[], clientChoice: ClientChoice | null): string | null {
  if (clientChoice === null) {
    return null;
  }
  if (clientChoice.kind === ClientChoiceKind.Any) {
    return "Any client";
  }
  const client: Client | undefined = clients.find((candidate: Client): boolean => candidate.key === clientChoice.key);
  return client ? client.name : clientChoice.key;
}
