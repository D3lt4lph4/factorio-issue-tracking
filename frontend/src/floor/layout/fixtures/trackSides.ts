// The straight sides of a track, and what two of them do where they meet: read by the tests of the tracks.
import { RAIL_WIDTH, TRACK_PITCH } from "../floorMeasures";
import { overlaps, type Point, type Rect } from "../geometry";
import type { TrackLayout } from "../track/trackLayout";

/** One side of the centre line of a track, from a corner to the next. */
export interface TrackSide {
  fromPoint: Point;
  toPoint: Point;
}

/** The last corner is joined to the first. */
export function sidesOf({ corners }: TrackLayout): TrackSide[] {
  return corners.map((fromPoint, cornerIndex) => ({ fromPoint, toPoint: corners[(cornerIndex + 1) % corners.length]! }));
}

/** The ground one side covers: its centre line widened to the width of the track. */
export function groundOf({ fromPoint, toPoint }: TrackSide): Rect {
  return {
    x: Math.min(fromPoint.x, toPoint.x) - RAIL_WIDTH / 2,
    y: Math.min(fromPoint.y, toPoint.y) - RAIL_WIDTH / 2,
    w: Math.abs(toPoint.x - fromPoint.x) + RAIL_WIDTH,
    h: Math.abs(toPoint.y - fromPoint.y) + RAIL_WIDTH,
  };
}

const isLevel = ({ fromPoint, toPoint }: TrackSide) => fromPoint.y === toPoint.y;

/** How two sides of two tracks lie: apart, crossing at a right angle where both are straight, or sharing ground in any other way. */
export function meetingOf(trackSide: TrackSide, otherSide: TrackSide): "apart" | "crossing" | "sharedGround" {
  if (!overlaps(groundOf(trackSide), groundOf(otherSide))) {
    return "apart";
  }
  if (isLevel(trackSide) === isLevel(otherSide)) {
    return "sharedGround";
  }
  const [levelSide, uprightSide] = isLevel(trackSide) ? [trackSide, otherSide] : [otherSide, trackSide];
  const crossingPoint = { x: uprightSide.fromPoint.x, y: levelSide.fromPoint.y };
  return isWellInside(levelSide, crossingPoint) && isWellInside(uprightSide, crossingPoint) ? "crossing" : "sharedGround";
}

/** Far enough from both corners of the side for it to be straight across the whole width of the other track. */
function isWellInside({ fromPoint, toPoint }: TrackSide, point: Point): boolean {
  return [fromPoint, toPoint].every((corner) => Math.abs(corner.x - point.x) + Math.abs(corner.y - point.y) >= TRACK_PITCH) && overlaps(groundOf({ fromPoint, toPoint }), { ...point, w: 0, h: 0 });
}
