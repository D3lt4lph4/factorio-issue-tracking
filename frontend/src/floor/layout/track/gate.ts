// The two gates by which each track passes through a factory, and the corridor outside each of them.
import type { Zone } from "../../../api/generated/Zone";
import type { Point, Size } from "../geometry";
import { factoryTopLeftPoint, gridPosition, type ZoneGrid } from "../zone/zoneGrid";
import type { Corridor, CorridorSide } from "./corridor";
import type { TracksInsideFactory } from "./tracksInsideFactory";

/** A factory as its tracks see it. */
export interface TrackedFactory {
  factoryKey: string;
  zone: Zone;
  size: Size;
  tracksInsideFactory: TracksInsideFactory;
}

/** Where a track passes the wall of a factory. */
export interface Gate {
  /** The corridor it opens on. */
  corridor: Corridor;
  /** The side of that corridor the factory stands on. */
  corridorSide: CorridorSide;
  /** Where the track comes out, along the corridor: a y on an upright corridor, an x on a level one. */
  positionAlongCorridor: number;
}

/** The gates of one track of a factory: west then east through a train station, north then south through a yard. */
export function gatesOfTrack({ zone, tracksInsideFactory }: TrackedFactory, trackPosition: number, zoneGrid: ZoneGrid): [Gate, Gate] {
  const { x, y }: Point = factoryTopLeftPoint(zone, zoneGrid);
  const centreLinePosition: number = tracksInsideFactory.centreLinePositions[trackPosition]!;
  if (tracksInsideFactory.direction === "level") {
    return gatesOnBothSides("upright", gridPosition(zone.column_number, zoneGrid.columnZoneSpans), y + centreLinePosition);
  }
  return gatesOnBothSides("level", gridPosition(zone.row_number, zoneGrid.rowZoneSpans), x + centreLinePosition);
}

function gatesOnBothSides(direction: Corridor["direction"], corridorNumberBefore: number, positionAlongCorridor: number): [Gate, Gate] {
  return [
    { corridor: { direction, corridorNumber: corridorNumberBefore }, corridorSide: "after", positionAlongCorridor },
    { corridor: { direction, corridorNumber: corridorNumberBefore + 1 }, corridorSide: "before", positionAlongCorridor },
  ];
}
