// Whether a work item matches the selected feature and team member; items that do not match are dimmed on the floor and hidden in the station panel.
import type { FloorItem } from "../api/generated/FloorItem";

export interface ItemFilters {
  featureId: number | null;
  teamMember: string | null;
}

/** A team member matches as an assignee or as a reviewer of one of the item's merge requests. */
export function matchesFilters(item: FloorItem, filters: ItemFilters): boolean {
  if (filters.featureId !== null && !item.features.includes(filters.featureId)) {
    return false;
  }
  if (filters.teamMember !== null) {
    const member = filters.teamMember;
    const assigned = item.assignees.includes(member);
    const reviewing = item.merge_requests.some((mergeRequest) => mergeRequest.reviewers.includes(member));
    return assigned || reviewing;
  }
  return true;
}
