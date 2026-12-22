// Whether a work item matches the selected feature, client and team member; items that do not match are dimmed on the floor and hidden in the station and storage panels.
import type { ItemMergeRequest } from "../api/generated/ItemMergeRequest";

/** Which clients the filter keeps: the work items of any client, or those of one client, named by its key. */
export type ClientChoice = { kind: "any" } | { kind: "one"; key: string };

export interface ItemFilters {
  /** The id of a feature, `"none"` for the work items belonging to no feature, null for all of them. */
  featureId: number | "none" | null;
  teamMember: string | null;
  client: ClientChoice | null;
}

/** What the filters look at: an item at a station has merge requests, a stored one has none yet. */
export interface FilteredItem {
  features: number[];
  /** The key of the client the item belongs to; null when it belongs to none. */
  client: string | null;
  assignees: string[];
  merge_requests?: ItemMergeRequest[];
}

export function filtersActive(filters: ItemFilters): boolean {
  return filters.featureId !== null || filters.teamMember !== null || filters.client !== null;
}

/** A team member matches as an assignee or as a reviewer of one of the item's merge requests. */
export function matchesFilters(item: FilteredItem, filters: ItemFilters): boolean {
  if (filters.featureId === "none" ? item.features.length > 0 : filters.featureId !== null && !item.features.includes(filters.featureId)) {
    return false;
  }
  if (filters.client !== null && (filters.client.kind === "any" ? item.client === null : item.client !== filters.client.key)) {
    return false;
  }
  if (filters.teamMember !== null) {
    const member = filters.teamMember;
    const assigned = item.assignees.includes(member);
    const reviewing = (item.merge_requests ?? []).some((mergeRequest) => mergeRequest.reviewers.includes(member));
    return assigned || reviewing;
  }
  return true;
}
