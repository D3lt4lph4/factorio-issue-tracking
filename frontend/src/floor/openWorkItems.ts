import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { FilteredWorkItem } from "./dimming";
import type { LineFloor } from "../api/generated/LineFloor";
import type { StationFloor } from "../api/generated/StationFloor";
import type { ParkedFloor } from "../api/generated/ParkedFloor";
import type { OrePatch } from "../api/generated/OrePatch";
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import type { StoredWorkItem } from "../api/generated/StoredWorkItem";
import type { FloorWorkItem } from "../api/generated/FloorWorkItem";
import type { OreWorkItem } from "../api/generated/OreWorkItem";

/** Every open work item of the floor: at the stations, in the storages, parked, spilled and ore. */
export function openWorkItems(floorSnapshot: FloorSnapshot): FilteredWorkItem[] {
  return [
    ...floorSnapshot.line_floors.flatMap((lineFloor: LineFloor): (StrayWorkItem | StoredWorkItem | FloorWorkItem)[] => [
      ...lineFloor.station_floors.flatMap((stationFloor: StationFloor): FloorWorkItem[] => stationFloor.floor_work_items),
      ...(lineFloor.storage_floor?.stored_work_items ?? []),
      ...lineFloor.parked_tank_floors.flatMap((parkedFloor: ParkedFloor): StrayWorkItem[] => parkedFloor.stray_work_items),
      ...lineFloor.spilled_work_items,
    ]),
    ...floorSnapshot.ore_patches.flatMap((patch: OrePatch): OreWorkItem[] => patch.ore_work_items),
  ];
}
