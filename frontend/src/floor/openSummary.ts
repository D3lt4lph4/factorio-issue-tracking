// The sentence beside the legend counting the open work items: all of them, those on the lines, those parked and those on none.
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";

/** "561 open: 217 on the lines, 115 parked, 229 on none", leaving out a count of zero; only the total when every open item is on a line. */
export function openSummary(snapshot: Pick<FloorSnapshot, "open" | "parked" | "off_floor">): string {
  if (snapshot.off_floor === 0 && snapshot.parked === 0) {
    return `${snapshot.open} open, all on the lines`;
  }
  const counts = [
    `${snapshot.open - snapshot.parked - snapshot.off_floor} on the lines`,
    ...(snapshot.parked > 0 ? [`${snapshot.parked} parked`] : []),
    ...(snapshot.off_floor > 0 ? [`${snapshot.off_floor} on none`] : []),
  ];
  return `${snapshot.open} open: ${counts.join(", ")}`;
}
