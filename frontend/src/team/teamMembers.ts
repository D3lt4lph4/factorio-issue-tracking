// The team members seen on the floor: every assignee (at a station, in a storage or a parked tank, spilled or in an ore patch)
// and every merge request reviewer, sorted. No state here.
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";

export function teamMembers(snapshot: FloorSnapshot): string[] {
  const names = new Set<string>();
  for (const line of snapshot.lines) {
    for (const station of line.stations) {
      for (const item of station.items) {
        item.assignees.forEach((name) => names.add(name));
        item.merge_requests.forEach((mergeRequest) => mergeRequest.reviewers.forEach((name) => names.add(name)));
      }
    }
    for (const item of [...(line.storage?.items ?? []), ...line.spilled, ...line.parked.flatMap((tank) => tank.items)]) {
      item.assignees.forEach((name) => names.add(name));
    }
  }
  for (const item of snapshot.ore.flatMap((patch) => patch.items)) {
    item.assignees.forEach((name) => names.add(name));
  }
  return [...names].sort((a, b) => a.localeCompare(b));
}
