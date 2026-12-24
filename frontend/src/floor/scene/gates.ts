// Where the walls of the factories are opened for the railway: one gate wherever a side of a track crosses a wall. The walls
// and the trains both read this list, so a gate and its opening always have the same place in it.
import type { FactoryLayout } from "../layout/factoryLayout";
import type { FloorLayout } from "../layout/floorLayout";
import type { Point, Rect } from "../layout/geometry";

export interface GateSpot {
  factory: FactoryLayout;
  wall: "north" | "south" | "west" | "east";
  /** Where the centre line of the track crosses the wall, in tiles. */
  at: Point;
  /** The index in `FloorLayout.tracks` of the track passing through: only its trains open this gate. */
  track: number;
}

/** Where a level or upright side, from `from` to `to`, goes through the walls of `rect`. */
function crossings(rect: Rect, from: Point, to: Point): Pick<GateSpot, "wall" | "at">[] {
  const between = (value: number, a: number, b: number) => value > Math.min(a, b) && value < Math.max(a, b);
  if (from.y === to.y) {
    if (!between(from.y, rect.y, rect.y + rect.h)) {
      return [];
    }
    return (["west", "east"] as const)
      .map((wall) => ({ wall, at: { x: wall === "west" ? rect.x : rect.x + rect.w, y: from.y } }))
      .filter(({ at }) => between(at.x, from.x, to.x));
  }
  if (!between(from.x, rect.x, rect.x + rect.w)) {
    return [];
  }
  return (["north", "south"] as const)
    .map((wall) => ({ wall, at: { x: from.x, y: wall === "north" ? rect.y : rect.y + rect.h } }))
    .filter(({ at }) => between(at.y, from.y, to.y));
}

/** Track by track, side by side of each in running order. */
export function gateSpots(layout: FloorLayout): GateSpot[] {
  return layout.tracks.flatMap(({ corners }, track) =>
    corners.flatMap((from, index) => {
      const to = corners[(index + 1) % corners.length]!;
      return layout.factories.flatMap((factory) => crossings(factory.rect, from, to).map((crossing) => ({ factory, track, ...crossing })));
    }),
  );
}
