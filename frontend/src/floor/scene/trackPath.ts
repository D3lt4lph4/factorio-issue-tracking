// The closed way the trains of a track follow: its level and upright sides, joined by rounded corners, in pixels. Pure
// geometry: no drawing.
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
const CORNER_RADIUS = 4 * TILE;

interface Piece {
  /** Where the piece starts along the track. */
  from: number;
  length: number;
  at(distance: number): PathPoint;
}

/** `corners` are those of the centre line, in tiles, in the order a train runs them. */
export function trackPath(corners: Point[]): TrackPath {
  const points = corners.map(({ x, y }) => ({ x: x * TILE, y: y * TILE }));
  const corner = (index: number) => points[index % points.length]!;
  // The side leaving each corner: its direction and its length.
  const sides = points.map((from, index) => {
    const to = corner(index + 1);
    const length = Math.hypot(to.x - from.x, to.y - from.y);
    return { dx: (to.x - from.x) / length, dy: (to.y - from.y) / length, length };
  });
  const radii = sides.map((side, index) => Math.min(CORNER_RADIUS, side.length / 2, sides[(index + sides.length - 1) % sides.length]!.length / 2));

  const straights: (Piece & { x: number; y: number; dx: number; dy: number })[] = [];
  const pieces: Piece[] = [];
  let length = 0;
  sides.forEach((side, index) => {
    const start = corner(index);
    const radius = radii[index]!;
    const x = start.x + side.dx * radius;
    const y = start.y + side.dy * radius;
    const { dx, dy } = side;
    const nextRadius = radii[(index + 1) % radii.length]!;
    const straight = {
      from: length,
      length: side.length - radius - nextRadius,
      x,
      y,
      dx,
      dy,
      at: (distance: number) => ({ x: x + dx * distance, y: y + dy * distance, angle: Math.atan2(dy, dx) }),
    };
    straights.push(straight);
    pieces.push(straight);
    length += straight.length;

    // The quarter turn into the next side: clockwise on screen when `turn` is positive.
    const next = sides[(index + 1) % sides.length]!;
    const turn = Math.sign(dx * next.dy - dy * next.dx);
    const end = corner(index + 1);
    const centreX = end.x - dx * nextRadius + next.dx * nextRadius;
    const centreY = end.y - dy * nextRadius + next.dy * nextRadius;
    const first = Math.atan2(end.y - dy * nextRadius - centreY, end.x - dx * nextRadius - centreX);
    const arc = {
      from: length,
      length: (Math.PI / 2) * nextRadius,
      at: (distance: number) => {
        const theta = first + (turn * distance) / nextRadius;
        return { x: centreX + nextRadius * Math.cos(theta), y: centreY + nextRadius * Math.sin(theta), angle: theta + (turn * Math.PI) / 2 };
      },
    };
    pieces.push(arc);
    length += arc.length;
  });

  return {
    length,
    at(distance: number): PathPoint {
      const along = ((distance % length) + length) % length;
      const piece = pieces.find((each) => along < each.from + each.length) ?? pieces[0]!;
      return piece.at(Math.max(0, along - piece.from));
    },
    distanceOf(point: Point): number {
      let best = 0;
      let nearest = Infinity;
      for (const straight of straights) {
        const along = Math.max(0, Math.min(straight.length, (point.x - straight.x) * straight.dx + (point.y - straight.y) * straight.dy));
        const gap = Math.hypot(point.x - straight.x - straight.dx * along, point.y - straight.y - straight.dy * along);
        if (gap < nearest) {
          nearest = gap;
          best = straight.from + along;
        }
      }
      return best;
    },
  };
}
