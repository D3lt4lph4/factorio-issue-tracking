// Whether a work item matches the selected feature and team member; items that do not match are dimmed on the floor and hidden in the station and storage panels.
import type { ItemMergeRequest } from "../api/generated/ItemMergeRequest";

export interface ItemFilters {
  featureId: number | null;
  teamMember: string | null;
}

/** What the filters look at: an item at a station has merge requests, a stored one has none yet. */
export interface FilteredItem {
  features: number[];
  assignees: string[];
  merge_requests?: ItemMergeRequest[];
}

export function filtersActive(filters: ItemFilters): boolean {
  return filters.featureId !== null || filters.teamMember !== null;
}

/** A team member matches as an assignee or as a reviewer of one of the item's merge requests. */
export function matchesFilters(item: FilteredItem, filters: ItemFilters): boolean {
  if (filters.featureId !== null && !item.features.includes(filters.featureId)) {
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
