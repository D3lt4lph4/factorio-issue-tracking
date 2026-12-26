// The straight sides of a track, from one corner to the next.
import type { Point } from "../geometry";
import type { TrackLayout } from "./trackLayout";

/** One side of the centre line of a track: level or upright. */
export interface TrackSide {
  fromPoint: Point;
  toPoint: Point;
}

/** The last corner is joined to the first. */
export function sidesOf({ corners }: Pick<TrackLayout, "corners">): TrackSide[] {
  return corners.map((fromPoint: Point, cornerIndex: number): TrackSide => ({ fromPoint, toPoint: corners[(cornerIndex + 1) % corners.length]! }));
}

export function isLevel({ fromPoint, toPoint }: TrackSide): boolean {
  return fromPoint.y === toPoint.y;
}
