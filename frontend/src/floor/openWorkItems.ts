import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { FilteredItem } from "./dimming";

/** Every open work item of the floor: at the stations, in the storages, parked, spilled and ore. */
export function openWorkItems(floorSnapshot: FloorSnapshot): FilteredItem[] {
  return [
    ...floorSnapshot.lines.flatMap((lineFloor) => [
      ...lineFloor.stations.flatMap((stationFloor) => stationFloor.items),
      ...(lineFloor.storage?.items ?? []),
      ...lineFloor.parked.flatMap((parkedFloor) => parkedFloor.items),
      ...lineFloor.spilled,
    ]),
    ...floorSnapshot.ore.flatMap((patch) => patch.items),
  ];
}
