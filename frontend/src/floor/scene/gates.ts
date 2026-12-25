// Where the walls of the factories are opened for the railway: one gate wherever a side of a track crosses a wall. The walls
// and the trains both read this list, so a gate and its opening always have the same place in it.
import type { FactoryLayout } from "../layout/factoryLayout";
import type { FloorLayout } from "../layout/floorLayout";
import type { Point, Rect } from "../layout/geometry";

export interface GateSpot {
  factoryLayout: FactoryLayout;
  wall: "north" | "south" | "west" | "east";
  /** Where the centre line of the track crosses the wall, in tiles. */
  crossingPoint: Point;
  /** The index in `FloorLayout.tracks` of the track passing through: only its trains open this gate. */
  trackIndex: number;
}

/** Where a level or upright side, from `fromPoint` to `toPoint`, goes through the walls of `rect`. */
function crossings(rect: Rect, fromPoint: Point, toPoint: Point): Pick<GateSpot, "wall" | "crossingPoint">[] {
  const between = (position: number, a: number, b: number) => position > Math.min(a, b) && position < Math.max(a, b);
  if (fromPoint.y === toPoint.y) {
    if (!between(fromPoint.y, rect.y, rect.y + rect.h)) {
      return [];
    }
    return (["west", "east"] as const)
      .map((wall) => ({ wall, crossingPoint: { x: wall === "west" ? rect.x : rect.x + rect.w, y: fromPoint.y } }))
      .filter(({ crossingPoint }) => between(crossingPoint.x, fromPoint.x, toPoint.x));
  }
  if (!between(fromPoint.x, rect.x, rect.x + rect.w)) {
    return [];
  }
  return (["north", "south"] as const)
    .map((wall) => ({ wall, crossingPoint: { x: fromPoint.x, y: wall === "north" ? rect.y : rect.y + rect.h } }))
    .filter(({ crossingPoint }) => between(crossingPoint.y, fromPoint.y, toPoint.y));
}

/** Track by track, side by side of each in running order. */
export function gateSpots(floorLayout: FloorLayout): GateSpot[] {
  return floorLayout.tracks.flatMap(({ corners }, trackIndex) =>
    corners.flatMap((fromPoint, index) => {
      const toPoint = corners[(index + 1) % corners.length]!;
      return floorLayout.factories.flatMap((factory) => crossings(factory.rect, fromPoint, toPoint).map((crossing) => ({ factoryLayout: factory, trackIndex, ...crossing })));
    }),
  );
}
