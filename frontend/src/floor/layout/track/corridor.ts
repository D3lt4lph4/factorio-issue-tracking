// The corridors: the open ground between the zones, where the tracks run in lanes from one factory to another.
import type { ZoneGrid, ZoneSpan } from "../zone/zoneGrid";
import type { CorridorSide } from "./CorridorSide";
import type { LaneSide } from "./LaneSide";
import { TrackDirection } from "./TrackDirection";

/** An upright corridor runs left or right of a zone column over the whole height of the floor, a level one above or below a zone row. */
export interface Corridor {
  direction: TrackDirection;
  /** Counted from 0 at the left, or from the top; the zone column or zone row at the same position of the grid comes right after it. */
  corridorNumber: number;
}

/**
 * The part of a track along one corridor, in a lane of its own. A run that ends at a factory has its lane on that factory's side of the
 * corridor; the runs in the middle are those that cross from one side to the other and those that reach no factory from this corridor.
 */
export interface CorridorRun {
  corridor: Corridor;
  laneSide: LaneSide;
  /** Measured before the corridors are widened for their lanes: they only serve to choose between ways and to put lanes in order. */
  runEnds: [RunEnd, RunEnd];
}

/** Where a track turns out of a corridor: into a gate, or into the lane of a corridor crossing this one. */
export interface RunEnd {
  /** A y in an upright corridor, an x in a level one. */
  positionAlongCorridor: number;
  corridorSideTurnedTo: CorridorSide;
}

export function runLength({ runEnds: [runEnd, otherRunEnd] }: Pick<CorridorRun, "runEnds">): number {
  return Math.abs(runEnd.positionAlongCorridor - otherRunEnd.positionAlongCorridor);
}

/** Upright corridors cross the level ones, and the other way round. */
export function corridorsCrossing({ direction }: Corridor, zoneGrid: ZoneGrid): Corridor[] {
  const crossingDirection: TrackDirection = direction === TrackDirection.Upright ? TrackDirection.Level : TrackDirection.Upright;
  return Array.from({ length: spansAlong(crossingDirection, zoneGrid).length + 1 }, (_: undefined, corridorNumber: number): Corridor => ({ direction: crossingDirection, corridorNumber }));
}

/** The zone columns lie between upright corridors, the zone rows between level ones. */
export function spansAlong(corridorDirection: TrackDirection, { columnZoneSpans, rowZoneSpans }: ZoneGrid): ZoneSpan[] {
  return corridorDirection === TrackDirection.Upright ? columnZoneSpans : rowZoneSpans;
}

export function isSameCorridor(corridor: Corridor, otherCorridor: Corridor): boolean {
  return corridor.direction === otherCorridor.direction && corridor.corridorNumber === otherCorridor.corridorNumber;
}
