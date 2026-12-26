// Where the walls of the factories are opened for the railway: one gate wherever a side of a track crosses a wall. The walls
// and the trains both read this list, so a gate and its opening always have the same place in it.
import type { FactoryLayout } from "../layout/factory/factoryLayout";
import type { FloorLayout } from "../layout/floorLayout";
import { RAIL_WIDTH } from "../layout/floorMeasures";
import type { Point, Rect } from "../layout/geometry";
import { Side } from "../layout/Side";
import type { TrackLayout } from "../layout/track/trackLayout";

export interface GateSpot {
  factoryLayout: FactoryLayout;
  wall: Side;
  /** Where the centre line of the track crosses the wall, in tiles. */
  crossingPoint: Point;
  /** The index in `FloorLayout.tracks` of the track passing through: only its trains open this gate. */
  trackIndex: number;
}

/** Where a level or upright side, from `fromPoint` to `toPoint`, goes through the walls of `rect`. */
function crossings(rect: Rect, fromPoint: Point, toPoint: Point): Pick<GateSpot, "wall" | "crossingPoint">[] {
  const between = (position: number, end: number, otherEnd: number): boolean => position > Math.min(end, otherEnd) && position < Math.max(end, otherEnd);
  if (fromPoint.y === toPoint.y) {
    if (!between(fromPoint.y, rect.y, rect.y + rect.h)) {
      return [];
    }
    return ([Side.West, Side.East] as const)
      .map((wall: Side): Pick<GateSpot, "wall" | "crossingPoint"> => ({ wall, crossingPoint: { x: wall === Side.West ? rect.x : rect.x + rect.w, y: fromPoint.y } }))
      .filter(({ crossingPoint }: Pick<GateSpot, "crossingPoint">): boolean => between(crossingPoint.x, fromPoint.x, toPoint.x));
  }
  if (!between(fromPoint.x, rect.x, rect.x + rect.w)) {
    return [];
  }
  return ([Side.North, Side.South] as const)
    .map((wall: Side): Pick<GateSpot, "wall" | "crossingPoint"> => ({ wall, crossingPoint: { x: fromPoint.x, y: wall === Side.North ? rect.y : rect.y + rect.h } }))
    .filter(({ crossingPoint }: Pick<GateSpot, "crossingPoint">): boolean => between(crossingPoint.y, fromPoint.y, toPoint.y));
}

/** Track by track, side by side of each in running order. */
export function gateSpots(floorLayout: FloorLayout): GateSpot[] {
  return floorLayout.tracks.flatMap(({ corners }: TrackLayout, trackIndex: number): GateSpot[] =>
    corners.flatMap((fromPoint: Point, index: number): GateSpot[] => {
      const toPoint: Point = corners[(index + 1) % corners.length]!;
      return floorLayout.factories.flatMap((factory: FactoryLayout): GateSpot[] => crossings(factory.rect, fromPoint, toPoint).map((crossing: Pick<GateSpot, "wall" | "crossingPoint">): GateSpot => ({ factoryLayout: factory, trackIndex, ...crossing })));
    }),
  );
}

/** How wide the north wall of a factory is from its left to the ground of the first track passing it, in tiles; the whole wall without any. */
export function wallWidthBeforeNorthGates({ factoryKey, rect }: FactoryLayout, factoryGateSpots: GateSpot[]): number {
  const northGateXs: number[] = factoryGateSpots.filter(({ factoryLayout, wall }: GateSpot): boolean => factoryLayout.factoryKey === factoryKey && wall === Side.North).map(({ crossingPoint }: GateSpot): number => crossingPoint.x);
  return Math.min(rect.w, ...northGateXs.map((northGateX: number): number => northGateX - RAIL_WIDTH / 2 - rect.x));
}
