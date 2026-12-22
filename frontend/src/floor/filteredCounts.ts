// The counts the floor shows while a filter is on: how many work items of a station, a storage, a parked tank, spilled items, an ore patch
// or a rocket match the selected feature, client and team member, and the totals of the sentence beside the legend. Pure TypeScript: no Vue, no drawing.
import type { Client } from "../api/generated/Client";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { Silo } from "../api/generated/Silo";
import { type FilteredItem, filtersActive, type ItemFilters, matchesFilters } from "./dimming";

/** How many of the items match the filters; null when no filter is on, and the place shows its own total. */
export function matchedCount(items: FilteredItem[], filters: ItemFilters): number | null {
  return filtersActive(filters) ? items.filter((item) => matchesFilters(item, filters)).length : null;
}

/**
 * How many work items of the rocket being loaded are assigned to the selected team member; null when none is selected or no rocket
 * is being loaded, and the silo shows its own count.
 */
export function loadedCount(silo: Silo, filters: ItemFilters): number | null {
  const member = filters.teamMember;
  if (member === null || !silo.loading) {
    return null;
  }
  // lean: a closed work item does not say which features it belongs to, so the rocket follows the team member only.
  return silo.loading_items.filter((item) => item.assignees.includes(member)).length;
}

/** The open work items the sentence beside the legend counts: all of them without a filter, those matching the filters with one. */
export function openCounts(snapshot: FloorSnapshot, filters: ItemFilters): Pick<FloorSnapshot, "open" | "parked" | "off_floor"> {
  if (!filtersActive(filters)) {
    return { open: snapshot.open, parked: snapshot.parked, off_floor: snapshot.off_floor };
  }
  const matched = (items: FilteredItem[]) => matchedCount(items, filters) ?? 0;
  let onLines = 0;
  let parked = 0;
  let offFloor = 0;
  for (const line of snapshot.lines) {
    onLines += matched(line.stations.flatMap((station) => station.items)) + matched(line.storage?.items ?? []);
    parked += matched(line.parked.flatMap((tank) => tank.items));
    offFloor += matched(line.spilled);
  }
  offFloor += matched(snapshot.ore.flatMap((patch) => patch.items));
  return { open: onLines + parked + offFloor, parked, off_floor: offFloor };
}

/**
 * What the filters are called in the sentence beside the legend: the feature's title or "No epic", the client's name or "Any client",
 * the team member, or several of them; null without a filter. `clients` are the clients of the configuration.
 */
export function filterName(snapshot: FloorSnapshot, clients: Client[], filters: ItemFilters): string | null {
  const feature =
    filters.featureId === "none" ? "No epic" : snapshot.features.find((candidate) => candidate.feature_id === filters.featureId)?.title;
  const chosen = filters.client;
  const client =
    chosen === null ? null : chosen.kind === "any" ? "Any client" : (clients.find((candidate) => candidate.key === chosen.key)?.name ?? chosen.key);
  const names = [feature, client, filters.teamMember].filter((name) => name != null);
  return names.length > 0 ? names.join(", ") : null;
}
