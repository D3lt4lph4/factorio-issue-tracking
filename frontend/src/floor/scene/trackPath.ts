// The closed way the trains of a track follow: its level and upright sides, joined by rounded corners, in pixels. Pure
// geometry: no drawing.
import { TRACK_CORNER_RADIUS } from "../layout/floorMeasures";
import type { Point } from "../layout/geometry";
import { TILE } from "./floorPalette";

export interface PathPoint {
  x: number;
  y: number;
  /** The direction of travel, in radians: 0 heads right, a quarter turn less heads up. */
  angle: number;
}

export interface TrackPath {
  length: number;
  /** The point `distance` along the track, in the order of its corners; any distance, the track wraps. */
  at(distance: number): PathPoint;
  /** How far along the track the point of its straight parts nearest to `point` (pixels) is. */
  distanceOf(point: Point): number;
}

/** A corner is rounded this much, never more than half the shorter of the two sides meeting there. */
const CORNER_RADIUS: number = TRACK_CORNER_RADIUS * TILE;

interface Piece {
  /** Where the piece starts along the track. */
  startDistance: number;
  length: number;
  at(distance: number): PathPoint;
}

/** The way a side of the track heads: a step of length 1 along it, `dy` growing downwards. */
interface Heading {
  dx: number;
  dy: number;
}

/** A side of the track, from one corner to the next. */
interface Side extends Heading {
  length: number;
}

/** What the corners leave straight of a side; it starts at `x`, `y`. */
interface Straight extends Piece, Heading, Point {}

/** Which way the track turns at a corner, as seen on screen. */
type TurnDirection = "clockwise" | "anticlockwise";

/** The two sides meet at a right angle: a track has no corner that turns nothing. */
function turnDirectionBetween(heading: Heading, nextHeading: Heading): TurnDirection {
  return heading.dx * nextHeading.dy - heading.dy * nextHeading.dx > 0 ? "clockwise" : "anticlockwise";
}

/** An angle grows clockwise on screen, where y grows downwards. */
function angleSignOf(turnDirection: TurnDirection): 1 | -1 {
  return turnDirection === "clockwise" ? 1 : -1;
}

/** `cornerPoints` are those of the centre line, in tiles, in the order a train runs them. */
export function trackPath(cornerPoints: Point[]): TrackPath {
  const points: Point[] = cornerPoints.map(({ x, y }) => ({ x: x * TILE, y: y * TILE }));
  const corner = (index: number): Point => points[index % points.length]!;
  // The side leaving each corner: its direction and its length.
  const sides: Side[] = points.map((from, index) => {
    const to: Point = corner(index + 1);
    const length: number = Math.hypot(to.x - from.x, to.y - from.y);
    return { dx: (to.x - from.x) / length, dy: (to.y - from.y) / length, length };
  });
  const radii: number[] = sides.map((side, index) => Math.min(CORNER_RADIUS, side.length / 2, sides[(index + sides.length - 1) % sides.length]!.length / 2));

  const straights: Straight[] = [];
  const pieces: Piece[] = [];
  let length: number = 0;
  sides.forEach((side, index) => {
    const start: Point = corner(index);
    const radius: number = radii[index]!;
    const x: number = start.x + side.dx * radius;
    const y: number = start.y + side.dy * radius;
    const { dx, dy }: Side = side;
    const nextRadius: number = radii[(index + 1) % radii.length]!;
    const straight: Straight = {
      startDistance: length,
      length: side.length - radius - nextRadius,
      x,
      y,
      dx,
      dy,
      at: (distance: number): PathPoint => ({ x: x + dx * distance, y: y + dy * distance, angle: Math.atan2(dy, dx) }),
    };
    straights.push(straight);
    pieces.push(straight);
    length += straight.length;

    // The quarter turn into the next side.
    const next: Side = sides[(index + 1) % sides.length]!;
    const turnSign: 1 | -1 = angleSignOf(turnDirectionBetween(side, next));
    const end: Point = corner(index + 1);
    const centreX: number = end.x - dx * nextRadius + next.dx * nextRadius;
    const centreY: number = end.y - dy * nextRadius + next.dy * nextRadius;
    const firstAngle: number = Math.atan2(end.y - dy * nextRadius - centreY, end.x - dx * nextRadius - centreX);
    const arc: Piece = {
      startDistance: length,
      length: (Math.PI / 2) * nextRadius,
      at: (distance: number): PathPoint => {
        const turnAngle: number = firstAngle + (turnSign * distance) / nextRadius;
        return { x: centreX + nextRadius * Math.cos(turnAngle), y: centreY + nextRadius * Math.sin(turnAngle), angle: turnAngle + (turnSign * Math.PI) / 2 };
      },
    };
    pieces.push(arc);
    length += arc.length;
  });

  return {
    length,
    at(distance: number): PathPoint {
      const distanceAlong: number = ((distance % length) + length) % length;
      const piece: Piece = pieces.find((each) => distanceAlong < each.startDistance + each.length) ?? pieces[0]!;
      return piece.at(Math.max(0, distanceAlong - piece.startDistance));
    },
    distanceOf(point: Point): number {
      let bestDistance: number = 0;
      let nearestGap: number = Infinity;
      for (const straight of straights) {
        const distanceAlong: number = Math.max(0, Math.min(straight.length, (point.x - straight.x) * straight.dx + (point.y - straight.y) * straight.dy));
        const gap: number = Math.hypot(point.x - straight.x - straight.dx * distanceAlong, point.y - straight.y - straight.dy * distanceAlong);
        if (gap < nearestGap) {
          nearestGap = gap;
          bestDistance = straight.startDistance + distanceAlong;
        }
      }
      return bestDistance;
    },
  };
}
