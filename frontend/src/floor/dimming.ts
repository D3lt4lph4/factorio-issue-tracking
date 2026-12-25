// Whether a work item matches the selected feature, client and team member.
import type { ItemMergeRequest } from "../api/generated/ItemMergeRequest";

/** Which clients the filter keeps: the work items of any client, or those of one client, named by its key. */
export type ClientChoice = { kind: "any" } | { kind: "one"; key: string };

export interface ItemFilters {
  /** The id of a feature, `"none"` for the work items belonging to no feature, null for all of them. */
  featureId: number | "none" | null;
  teamMember: string | null;
  clientChoice: ClientChoice | null;
}

/** What the filters look at: an item at a station has merge requests, a stored one has none yet. */
export interface FilteredItem {
  feature_ids: number[];
  /** The key of the client the item belongs to; null when it belongs to none. */
  client_key: string | null;
  assignees: string[];
  item_merge_requests?: ItemMergeRequest[];
}

export function filtersActive(itemFilters: ItemFilters): boolean {
  return itemFilters.featureId !== null || itemFilters.teamMember !== null || itemFilters.clientChoice !== null;
}

export function matchesFilters(filteredItem: FilteredItem, itemFilters: ItemFilters): boolean {
  return matchesFeature(filteredItem, itemFilters.featureId) && matchesClient(filteredItem, itemFilters.clientChoice) && matchesTeamMember(filteredItem, itemFilters.teamMember);
}

function matchesFeature(filteredItem: FilteredItem, featureId: ItemFilters["featureId"]): boolean {
  if (featureId === null) {
    return true;
  }
  if (featureId === "none") {
    return filteredItem.feature_ids.length === 0;
  }
  return filteredItem.feature_ids.includes(featureId);
}

function matchesClient(filteredItem: FilteredItem, clientChoice: ClientChoice | null): boolean {
  if (clientChoice === null) {
    return true;
  }
  if (clientChoice.kind === "any") {
    return filteredItem.client_key !== null;
  }
  return filteredItem.client_key === clientChoice.key;
}

/** A team member matches as an assignee or as a reviewer of one of the item's merge requests. */
function matchesTeamMember(filteredItem: FilteredItem, teamMember: string | null): boolean {
  if (teamMember === null) {
    return true;
  }
  const itemMergeRequests = filteredItem.item_merge_requests ?? [];
  return filteredItem.assignees.includes(teamMember) || itemMergeRequests.some((mergeRequest) => mergeRequest.reviewers.includes(teamMember));
}
