import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { LineFloor } from "../api/generated/LineFloor";

/** What the snapshot holds of the line with this key; undefined when it does not have that line. */
export function lineFloorOf(floorSnapshot: FloorSnapshot, lineKey: string): LineFloor | undefined {
  return floorSnapshot.line_floors.find((lineFloor: LineFloor): boolean => lineFloor.key === lineKey);
}
