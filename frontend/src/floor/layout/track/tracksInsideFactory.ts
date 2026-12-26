// The tracks where they run through a factory, side by side: along the ends of its columns, their platforms and silos (its train station), or through the yard
// inside the east wall of a factory of rows. Every place is measured from the top left corner of the factory.
import { FLOOR_MARGIN, PLATFORM_GAP, RAIL_WIDTH, SILO_SIZE, TRACK_PITCH, YARD_TRACK_PITCH, YARD_WIDTH } from "../floorMeasures";
import type { Point, Rect, Size } from "../geometry";
import { TrackDirection } from "./TrackDirection";

/** Where a wagon stops for a line: the x of the middle of its platform, and how many work items its train carries so far. */
export interface WagonStop {
  centreX: number;
  loadedWorkItemCount: number;
}

/** The tracks of one factory; each runs straight from one wall to the opposite one. */
export interface TracksInsideFactory {
  /** Level through a train station, from the west wall to the east one; upright through a yard, from the north wall to the south one. */
  direction: TrackDirection;
  /** The centre line of each track: its y in a train station, from top to bottom, its x in a yard, from left to right. */
  centreLinePositions: number[];
  /** Where the trains stop on each track, in the same order. */
  stopPoints: Point[];
  /** One per platform of a train station, left to right, the same on all its tracks; empty where no line ships by train. */
  wagonStops: WagonStop[];
  /** The platform built for each track of a yard, in the same order; empty in a train station: a column shipping by train has its own. */
  yardPlatformRects: Rect[];
}

/** The tracks of a factory of columns. The trains stop half-way between the first platform and the last; without any platform, at half the width of the factory. */
export function layTrainStation({ factoryWidth, topTrackCentreY, trackCount, wagonStops }: { factoryWidth: number; topTrackCentreY: number; trackCount: number; wagonStops: WagonStop[] }): TracksInsideFactory {
  const centreLinePositions: number[] = Array.from({ length: trackCount }, (_: undefined, trackPosition: number): number => topTrackCentreY + trackPosition * TRACK_PITCH);
  let stopX: number = factoryWidth / 2;
  if (wagonStops.length > 0) {
    stopX = (wagonStops[0]!.centreX + wagonStops.at(-1)!.centreX) / 2;
  }
  return { direction: TrackDirection.Level, centreLinePositions, stopPoints: centreLinePositions.map((y: number): Point => ({ x: stopX, y })), wagonStops, yardPlatformRects: [] };
}

/** The ground a yard adds to a factory of rows. */
export function yardWidth(trackCount: number): number {
  return trackCount === 0 ? 0 : YARD_WIDTH + (trackCount - 1) * YARD_TRACK_PITCH;
}

/** The tracks of a factory of rows, the last one along its east wall. The trains stop at half its height, east of the platform built for their track. */
export function layYard(factorySize: Size, trackCount: number): TracksInsideFactory {
  const lastCentreX: number = factorySize.width - FLOOR_MARGIN - RAIL_WIDTH / 2;
  const stopY: number = factorySize.height / 2;
  const centreLinePositions: number[] = Array.from({ length: trackCount }, (_: undefined, trackPosition: number): number => lastCentreX - (trackCount - 1 - trackPosition) * YARD_TRACK_PITCH);
  return {
    direction: TrackDirection.Upright,
    centreLinePositions,
    stopPoints: centreLinePositions.map((x: number): Point => ({ x, y: stopY })),
    wagonStops: [],
    yardPlatformRects: centreLinePositions.map((x: number): Rect => ({
      x: x - RAIL_WIDTH / 2 - PLATFORM_GAP - SILO_SIZE,
      y: stopY - SILO_SIZE / 2,
      w: SILO_SIZE,
      h: SILO_SIZE,
    })),
  };
}
