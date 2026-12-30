import type { FloorPlan } from "../api/generated/FloorPlan";
import type { Line } from "../api/generated/Line";

/** The line of the floor plan with this key; undefined when there is none. */
export function configuredLine(floorPlan: FloorPlan, lineKey: string): Line | undefined {
  return floorPlan.lines.find((line: Line): boolean => line.key === lineKey);
}
