// The sentence beside the legend counting the open work items: all of them, those on the lines, those parked and those on none;
// under a filter, the same counts for the matching work items, after the name of the filter.
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";

/**
 * "561 open: 217 on the lines, 115 parked, 229 on none", leaving out a count of zero; only the total when every open item is on a line.
 * With the name of a filter, "alice: 14 open: 8 on the lines, 3 parked, 3 on none".
 */
export function openSummary(snapshot: Pick<FloorSnapshot, "open" | "parked" | "off_floor">, filterName: string | null = null): string {
  const of = filterName === null ? "" : `${filterName}: `;
  if (snapshot.off_floor === 0 && snapshot.parked === 0) {
    return `${of}${snapshot.open} open, all on the lines`;
  }
  const counts = [
    `${snapshot.open - snapshot.parked - snapshot.off_floor} on the lines`,
    ...(snapshot.parked > 0 ? [`${snapshot.parked} parked`] : []),
    ...(snapshot.off_floor > 0 ? [`${snapshot.off_floor} on none`] : []),
  ];
  return `${of}${snapshot.open} open: ${counts.join(", ")}`;
}
