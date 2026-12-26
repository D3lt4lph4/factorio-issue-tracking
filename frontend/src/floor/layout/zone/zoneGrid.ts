// Where the zones lie on the floor, from the sizes of the factories standing in them and the lanes of the corridors between them.
import type { Zone } from "../../../api/generated/Zone";
import { CORRIDOR_BASE_WIDTH, EMPTY_ZONE_SIDE, TRACK_PITCH } from "../floorMeasures";
import type { Point, Size } from "../geometry";

/** A factory as the grid sees it. */
export interface FactoryInZone {
  zone: Zone;
  size: Size;
}

/** The ground of one zone column, from its left to its right, or of one zone row, from its top to its bottom. */
export interface ZoneSpan {
  /** The number of the column or of the row, as in the name of the zone. */
  zoneNumber: number;
  startPosition: number;
  endPosition: number;
}

/** The zone columns and zone rows that hold a factory, in their order. Those without any are left out: they only widen the corridor they lie in. */
export interface ZoneGrid {
  columnZoneSpans: ZoneSpan[];
  rowZoneSpans: ZoneSpan[];
}

/**
 * How many lanes run in each corridor. The upright corridors are numbered from the left: 0 runs left of the first zone column of the grid,
 * 1 between the first and the second, and the last one right of them all; the level corridors likewise from the top.
 */
export interface CorridorLaneCounts {
  uprightCorridors: number[];
  levelCorridors: number[];
}

export const NO_LANES: CorridorLaneCounts = { uprightCorridors: [], levelCorridors: [] };

/**
 * A zone column is as wide as its widest factory, a zone row as tall as its tallest. Between two of them lies a corridor: a base width, room
 * for its lanes and, for every column or row without a factory in between, the smallest side of a zone and one more base width.
 */
export function layZoneGrid(factoriesInZones: FactoryInZone[], { uprightCorridors, levelCorridors }: CorridorLaneCounts): ZoneGrid {
  return {
    columnZoneSpans: laySpans(
      factoriesInZones.map(({ zone, size }: FactoryInZone): NeededZoneLength => ({ zoneNumber: zone.column_number, neededLength: size.width })),
      uprightCorridors,
    ),
    rowZoneSpans: laySpans(
      factoriesInZones.map(({ zone, size }: FactoryInZone): NeededZoneLength => ({ zoneNumber: zone.row_number, neededLength: size.height })),
      levelCorridors,
    ),
  };
}

/** The length one factory needs of the zone column or zone row it stands in. */
interface NeededZoneLength {
  zoneNumber: number;
  neededLength: number;
}

function laySpans(neededLengths: NeededZoneLength[], corridorLaneCounts: number[]): ZoneSpan[] {
  const zoneNumbers: number[] = [...new Set(neededLengths.map(({ zoneNumber }: NeededZoneLength): number => zoneNumber))].sort((zoneNumber: number, otherZoneNumber: number): number => zoneNumber - otherZoneNumber);
  const zoneSpans: ZoneSpan[] = [];
  for (const zoneNumber of zoneNumbers) {
    const previousZoneSpan: ZoneSpan | undefined = zoneSpans.at(-1);
    let startPosition: number = 0;
    if (previousZoneSpan) {
      const emptyZoneCount: number = zoneNumber - previousZoneSpan.zoneNumber - 1;
      startPosition = previousZoneSpan.endPosition + corridorWidth(corridorLaneCounts[zoneSpans.length] ?? 0, emptyZoneCount);
    }
    const lengthsInZone: number[] = neededLengths.filter((needed: NeededZoneLength): boolean => needed.zoneNumber === zoneNumber).map(({ neededLength }: NeededZoneLength): number => neededLength);
    // The next span starts on a whole tile, as belts do.
    zoneSpans.push({ zoneNumber, startPosition, endPosition: startPosition + Math.ceil(Math.max(...lengthsInZone)) });
  }
  return zoneSpans;
}

function corridorWidth(laneCount: number, emptyZoneCount: number): number {
  return CORRIDOR_BASE_WIDTH + laneCount * TRACK_PITCH + emptyZoneCount * (EMPTY_ZONE_SIDE + CORRIDOR_BASE_WIDTH);
}

/** A factory stands at the top left of its zone, so that it stays in place when another one grows the zone. */
export function factoryTopLeftPoint(zone: Zone, zoneGrid: ZoneGrid): Point {
  return {
    x: zoneGrid.columnZoneSpans[gridPosition(zone.column_number, zoneGrid.columnZoneSpans)]!.startPosition,
    y: zoneGrid.rowZoneSpans[gridPosition(zone.row_number, zoneGrid.rowZoneSpans)]!.startPosition,
  };
}

/** The position of a zone column or zone row among those that hold a factory. The corridor before it has the same number. */
export function gridPosition(zoneNumber: number, zoneSpans: ZoneSpan[]): number {
  return zoneSpans.findIndex((zoneSpan: ZoneSpan): boolean => zoneSpan.zoneNumber === zoneNumber);
}
