// Whether a work item matches the selected feature, client and team member.
import type { WorkItemMergeRequest } from "../api/generated/WorkItemMergeRequest";
import { ClientChoiceKind } from "./ClientChoiceKind";
import { FeatureChoiceKind } from "./FeatureChoiceKind";

/** Which clients the filter keeps: the work items of any client, or those of one client, named by its key. */
export type ClientChoice = { kind: typeof ClientChoiceKind.Any } | { kind: typeof ClientChoiceKind.One; key: string };

/** Which feature the filter keeps: the work items belonging to no feature, or those of one feature, named by its id at its source. */
export type FeatureChoice = { kind: typeof FeatureChoiceKind.None } | { kind: typeof FeatureChoiceKind.One; featureId: string };

/** What the page filters by; each is null while it keeps every work item. */
export interface WorkItemFilters {
  featureChoice: FeatureChoice | null;
  teamMember: string | null;
  clientChoice: ClientChoice | null;
}

/** What the filters look at: an item at a station has merge requests, a stored one has none yet. */
export interface FilteredWorkItem {
  feature_ids: string[];
  /** The key of the client the item belongs to; null when it belongs to none. */
  client_key: string | null;
  assignees: string[];
  work_item_merge_requests?: WorkItemMergeRequest[];
}

export function filtersActive(workItemFilters: WorkItemFilters): boolean {
  return workItemFilters.featureChoice !== null || workItemFilters.teamMember !== null || workItemFilters.clientChoice !== null;
}

export function matchesFilters(filteredWorkItem: FilteredWorkItem, workItemFilters: WorkItemFilters): boolean {
  return matchesFeature(filteredWorkItem, workItemFilters.featureChoice) && matchesClient(filteredWorkItem, workItemFilters.clientChoice) && matchesTeamMember(filteredWorkItem, workItemFilters.teamMember);
}

function matchesFeature(filteredWorkItem: FilteredWorkItem, featureChoice: FeatureChoice | null): boolean {
  if (featureChoice === null) {
    return true;
  }
  if (featureChoice.kind === FeatureChoiceKind.None) {
    return filteredWorkItem.feature_ids.length === 0;
  }
  return filteredWorkItem.feature_ids.includes(featureChoice.featureId);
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
