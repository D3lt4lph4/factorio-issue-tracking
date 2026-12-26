// The team members seen on the floor: every assignee and every merge request reviewer of the open work items, sorted.
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { openWorkItems } from "../floor/openWorkItems";

export function teamMembers(floorSnapshot: FloorSnapshot): string[] {
  const names: Set<string> = new Set();
  for (const filteredWorkItem of openWorkItems(floorSnapshot)) {
    filteredWorkItem.assignees.forEach((name) => names.add(name));
    filteredWorkItem.work_item_merge_requests?.forEach((mergeRequest) => mergeRequest.reviewers.forEach((name) => names.add(name)));
  }
  return [...names].sort((a, b) => a.localeCompare(b));
}
