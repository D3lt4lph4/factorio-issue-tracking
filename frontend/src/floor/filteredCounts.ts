// The counts the floor shows while a filter is on: how many work items of a station, a storage, a parked tank, spilled items, an ore patch
// or a rocket match the selected feature, client and team member, and the totals of the sentence beside the legend.
import type { Client } from "../api/generated/Client";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { Silo } from "../api/generated/Silo";
import { type ClientChoice, type FilteredItem, filtersActive, type ItemFilters, matchesFilters } from "./dimming";
import { openWorkItems } from "./openWorkItems";

/** How many of the items match the filters; null when no filter is on. */
export function matchedCount(filteredItems: FilteredItem[], itemFilters: ItemFilters): number | null {
  return filtersActive(itemFilters) ? filteredItems.filter((filteredItem) => matchesFilters(filteredItem, itemFilters)).length : null;
}

/**
 * How many work items of the rocket being loaded are assigned to the selected team member; null when none is selected or no rocket
 * is being loaded.
 */
export function loadedCount(silo: Silo, itemFilters: ItemFilters): number | null {
  const member = itemFilters.teamMember;
  if (member === null || !silo.loading_rocket) {
    return null;
  }
  // lean: a closed work item does not say which features it belongs to, so the rocket follows the team member only.
  return silo.loading_rocket_items.filter((rocketItem) => rocketItem.assignees.includes(member)).length;
}

/** The open work items the sentence beside the legend counts: all of them without a filter, those matching the filters with one. */
export function openCounts(floorSnapshot: FloorSnapshot, itemFilters: ItemFilters): Pick<FloorSnapshot, "open_work_item_count" | "parked_work_item_count" | "off_floor_work_item_count"> {
  if (!filtersActive(itemFilters)) {
    return {
      open_work_item_count: floorSnapshot.open_work_item_count,
      parked_work_item_count: floorSnapshot.parked_work_item_count,
      off_floor_work_item_count: floorSnapshot.off_floor_work_item_count,
    };
  }
  const matchingItemCount = (filteredItems: FilteredItem[]) => filteredItems.filter((filteredItem) => matchesFilters(filteredItem, itemFilters)).length;
  const parkedStrayItems = floorSnapshot.line_floors.flatMap((lineFloor) => lineFloor.parked_tank_floors.flatMap((parkedFloor) => parkedFloor.stray_items));
  const strayItems = [...floorSnapshot.line_floors.flatMap((lineFloor) => lineFloor.spilled_items), ...floorSnapshot.ore_patches.flatMap((patch) => patch.stray_items)];
  return {
    open_work_item_count: matchingItemCount(openWorkItems(floorSnapshot)),
    parked_work_item_count: matchingItemCount(parkedStrayItems),
    off_floor_work_item_count: matchingItemCount(strayItems),
  };
}

/**
 * What the filters are called in the sentence beside the legend: the feature's title or "No epic", the client's name or "Any client",
 * the team member, or several of them; null without a filter. `clients` are the clients of the configuration.
 */
export function filterName(floorSnapshot: FloorSnapshot, clients: Client[], itemFilters: ItemFilters): string | null {
  const filterNames = [featureFilterName(floorSnapshot, itemFilters.featureId), clientFilterName(clients, itemFilters.clientChoice), itemFilters.teamMember].filter(
    (name) => name !== null,
  );
  return filterNames.length > 0 ? filterNames.join(", ") : null;
}

/** Null without a feature filter, and for a feature the snapshot no longer has. */
function featureFilterName(floorSnapshot: FloorSnapshot, featureId: ItemFilters["featureId"]): string | null {
  if (featureId === "none") {
    return "No epic";
  }
  const featureProgress = floorSnapshot.feature_progresses.find((candidate) => candidate.feature_id === featureId);
  return featureProgress ? featureProgress.title : null;
}

function clientFilterName(clients: Client[], clientChoice: ClientChoice | null): string | null {
  if (clientChoice === null) {
    return null;
  }
  if (clientChoice.kind === "any") {
    return "Any client";
  }
  const client = clients.find((candidate) => candidate.key === clientChoice.key);
  return client ? client.name : clientChoice.key;
}
