// The sentence beside the legend counting the open work items: all of them, those on the lines and those on none.
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";

/** "592 open: 213 on the lines, 379 on none"; only the total when every open item is on a line. */
export function openSummary(snapshot: Pick<FloorSnapshot, "open" | "off_floor">): string {
  if (snapshot.off_floor === 0) {
    return `${snapshot.open} open, all on the lines`;
  }
  return `${snapshot.open} open: ${snapshot.open - snapshot.off_floor} on the lines, ${snapshot.off_floor} on none`;
}
