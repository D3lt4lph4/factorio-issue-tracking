// The sentence beside the legend counting the open work items: all of them, those on the lines, those parked and those on none;
// under a filter, the same counts for the matching work items, after the name of the filter.
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";

/**
 * "561 open: 217 on the lines, 115 parked, 229 on none", leaving out a count of zero; only the total when every open item is on a line.
 * With the name of a filter, "alice: 14 open: 8 on the lines, 3 parked, 3 on none".
 */
export function openSummary(openWorkItemCounts: Pick<FloorSnapshot, "open_work_item_count" | "parked_work_item_count" | "off_floor_work_item_count">, filterName: string | null = null): string {
  const filterPrefix: string = filterName === null ? "" : `${filterName}: `;
  if (openWorkItemCounts.off_floor_work_item_count === 0 && openWorkItemCounts.parked_work_item_count === 0) {
    return `${filterPrefix}${openWorkItemCounts.open_work_item_count} open, all on the lines`;
  }
  const countTexts: string[] = [
    `${openWorkItemCounts.open_work_item_count - openWorkItemCounts.parked_work_item_count - openWorkItemCounts.off_floor_work_item_count} on the lines`,
    ...(openWorkItemCounts.parked_work_item_count > 0 ? [`${openWorkItemCounts.parked_work_item_count} parked`] : []),
    ...(openWorkItemCounts.off_floor_work_item_count > 0 ? [`${openWorkItemCounts.off_floor_work_item_count} on none`] : []),
  ];
  return `${filterPrefix}${openWorkItemCounts.open_work_item_count} open: ${countTexts.join(", ")}`;
}
