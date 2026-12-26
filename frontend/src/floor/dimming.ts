// Whether a work item matches the selected feature, client and team member.
import type { WorkItemMergeRequest } from "../api/generated/WorkItemMergeRequest";
import { NO_FEATURE } from "../feature/noFeature";
import { ClientChoiceKind } from "./ClientChoiceKind";

/** Which clients the filter keeps: the work items of any client, or those of one client, named by its key. */
export type ClientChoice = { kind: typeof ClientChoiceKind.Any } | { kind: typeof ClientChoiceKind.One; key: string };

export interface WorkItemFilters {
  /** The id of a feature, `NO_FEATURE` for the work items belonging to no feature, null for all of them. */
  featureId: number | typeof NO_FEATURE | null;
  teamMember: string | null;
  clientChoice: ClientChoice | null;
}

/** What the filters look at: an item at a station has merge requests, a stored one has none yet. */
export interface FilteredWorkItem {
  feature_ids: number[];
  /** The key of the client the item belongs to; null when it belongs to none. */
  client_key: string | null;
  assignees: string[];
  work_item_merge_requests?: WorkItemMergeRequest[];
}

export function filtersActive(workItemFilters: WorkItemFilters): boolean {
  return workItemFilters.featureId !== null || workItemFilters.teamMember !== null || workItemFilters.clientChoice !== null;
}

export function matchesFilters(filteredWorkItem: FilteredWorkItem, workItemFilters: WorkItemFilters): boolean {
  return matchesFeature(filteredWorkItem, workItemFilters.featureId) && matchesClient(filteredWorkItem, workItemFilters.clientChoice) && matchesTeamMember(filteredWorkItem, workItemFilters.teamMember);
}

function matchesFeature(filteredWorkItem: FilteredWorkItem, featureId: WorkItemFilters["featureId"]): boolean {
  if (featureId === null) {
    return true;
  }
  if (featureId === NO_FEATURE) {
    return filteredWorkItem.feature_ids.length === 0;
  }
  return filteredWorkItem.feature_ids.includes(featureId);
}

function matchesClient(filteredWorkItem: FilteredWorkItem, clientChoice: ClientChoice | null): boolean {
  if (clientChoice === null) {
    return true;
  }
  if (clientChoice.kind === ClientChoiceKind.Any) {
    return filteredWorkItem.client_key !== null;
  }
  return filteredWorkItem.client_key === clientChoice.key;
}

/** A team member matches as an assignee or as a reviewer of one of the item's merge requests. */
function matchesTeamMember(filteredWorkItem: FilteredWorkItem, teamMember: string | null): boolean {
  if (teamMember === null) {
    return true;
  }
  const workItemMergeRequests: WorkItemMergeRequest[] = filteredWorkItem.work_item_merge_requests ?? [];
  return filteredWorkItem.assignees.includes(teamMember) || workItemMergeRequests.some((mergeRequest: WorkItemMergeRequest): boolean => mergeRequest.reviewers.includes(teamMember));
}
