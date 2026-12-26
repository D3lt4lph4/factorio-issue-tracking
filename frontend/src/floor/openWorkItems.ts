import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { FilteredWorkItem } from "./dimming";

/** Every open work item of the floor: at the stations, in the storages, parked, spilled and ore. */
export function openWorkItems(floorSnapshot: FloorSnapshot): FilteredWorkItem[] {
  return [
    ...floorSnapshot.line_floors.flatMap((lineFloor) => [
      ...lineFloor.station_floors.flatMap((stationFloor) => stationFloor.floor_work_items),
      ...(lineFloor.storage_floor?.stored_work_items ?? []),
      ...lineFloor.parked_tank_floors.flatMap((parkedFloor) => parkedFloor.stray_work_items),
      ...lineFloor.spilled_work_items,
    ]),
    ...floorSnapshot.ore_patches.flatMap((patch) => patch.stray_work_items),
  ];
}
