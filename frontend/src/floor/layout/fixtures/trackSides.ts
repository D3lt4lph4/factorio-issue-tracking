// The ground the sides of a track cover, and what two of them do where they meet: read by the tests of the tracks.
import { RAIL_WIDTH, TRACK_PITCH } from "../floorMeasures";
import { overlaps, type Point, type Rect } from "../geometry";
import { isLevel, type TrackSide } from "../track/trackSide";

/** The ground one side covers: its centre line widened to the width of the track. */
export function groundOf({ fromPoint, toPoint }: TrackSide): Rect {
  return {
    x: Math.min(fromPoint.x, toPoint.x) - RAIL_WIDTH / 2,
    y: Math.min(fromPoint.y, toPoint.y) - RAIL_WIDTH / 2,
    w: Math.abs(toPoint.x - fromPoint.x) + RAIL_WIDTH,
    h: Math.abs(toPoint.y - fromPoint.y) + RAIL_WIDTH,
  };
}

/** How two sides of two tracks lie: apart, crossing at a right angle where both are straight, or sharing ground in any other way. */
export function meetingOf(trackSide: TrackSide, otherSide: TrackSide): "apart" | "crossing" | "sharedGround" {
  if (!overlaps(groundOf(trackSide), groundOf(otherSide))) {
    return "apart";
  }
  if (isLevel(trackSide) === isLevel(otherSide)) {
    return "sharedGround";
  }
  const [levelSide, uprightSide]: [TrackSide, TrackSide] = isLevel(trackSide) ? [trackSide, otherSide] : [otherSide, trackSide];
  const crossingPoint: Point = { x: uprightSide.fromPoint.x, y: levelSide.fromPoint.y };
  return isWellInside(levelSide, crossingPoint) && isWellInside(uprightSide, crossingPoint) ? "crossing" : "sharedGround";
}

/** Far enough from both corners of the side for it to be straight across the whole width of the other track. */
function isWellInside({ fromPoint, toPoint }: TrackSide, point: Point): boolean {
  return [fromPoint, toPoint].every((corner) => Math.abs(corner.x - point.x) + Math.abs(corner.y - point.y) >= TRACK_PITCH) && overlaps(groundOf({ fromPoint, toPoint }), { ...point, w: 0, h: 0 });
}
