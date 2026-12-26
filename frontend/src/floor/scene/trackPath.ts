// The closed way the trains of a track follow: its level and upright sides, joined by rounded corners, in pixels. Pure
// geometry: no drawing.
import { TRACK_CORNER_RADIUS } from "../layout/floorMeasures";
import type { Point } from "../layout/geometry";
import { TILE } from "./floorPalette";
import { TurnDirection } from "./TurnDirection";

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

/** The two sides meet at a right angle: a track has no corner that turns nothing. */
function turnDirectionBetween(heading: Heading, nextHeading: Heading): TurnDirection {
  return heading.dx * nextHeading.dy - heading.dy * nextHeading.dx > 0 ? TurnDirection.Clockwise : TurnDirection.Anticlockwise;
}

/** An angle grows clockwise on screen, where y grows downwards. */
function angleSignOf(turnDirection: TurnDirection): number {
  return turnDirection === TurnDirection.Clockwise ? 1 : -1;
}

/** The sides leaving each corner, in the order of the corners. */
function sidesBetween(points: Point[]): Side[] {
  return points.map((from: Point, index: number): Side => {
    const to: Point = points[(index + 1) % points.length]!;
    const length: number = Math.hypot(to.x - from.x, to.y - from.y);
    return { dx: (to.x - from.x) / length, dy: (to.y - from.y) / length, length };
  });
}

/** How much each corner is rounded, in the order of the sides leaving them. */
function cornerRadiiOf(sides: Side[]): number[] {
  return sides.map((side: Side, index: number): number => Math.min(CORNER_RADIUS, side.length / 2, sides[(index + sides.length - 1) % sides.length]!.length / 2));
}

/** What the rounded corners at its two ends leave straight of a side. */
function straightOfSide({ startDistance, side, cornerPoint, radius, nextRadius }: { startDistance: number; side: Side; cornerPoint: Point; radius: number; nextRadius: number }): Straight {
  const x: number = cornerPoint.x + side.dx * radius;
  const y: number = cornerPoint.y + side.dy * radius;
  const { dx, dy }: Side = side;
  return {
    startDistance,
    length: side.length - radius - nextRadius,
    x,
    y,
    dx,
    dy,
    at: (distance: number): PathPoint => ({ x: x + dx * distance, y: y + dy * distance, angle: Math.atan2(dy, dx) }),
  };
}

/** The quarter turn at the corner `end`, from a side into the next one. */
function quarterTurn({ startDistance, side, nextSide, end, radius }: { startDistance: number; side: Side; nextSide: Side; end: Point; radius: number }): Piece {
  const { dx, dy }: Side = side;
  const turnSign: number = angleSignOf(turnDirectionBetween(side, nextSide));
  const centreX: number = end.x - dx * radius + nextSide.dx * radius;
  const centreY: number = end.y - dy * radius + nextSide.dy * radius;
  const firstAngle: number = Math.atan2(end.y - dy * radius - centreY, end.x - dx * radius - centreX);
  return {
    startDistance,
    length: (Math.PI / 2) * radius,
    at: (distance: number): PathPoint => {
      const turnAngle: number = firstAngle + (turnSign * distance) / radius;
      return { x: centreX + radius * Math.cos(turnAngle), y: centreY + radius * Math.sin(turnAngle), angle: turnAngle + (turnSign * Math.PI) / 2 };
    },
  };
}

/** The track in the order a train runs it: each side's straight part, then the turn into the next one. */
interface TrackPieces {
  straights: Straight[];
  pieces: Piece[];
  length: number;
}

function piecesOfTrack(points: Point[]): TrackPieces {
  const sides: Side[] = sidesBetween(points);
  const radii: number[] = cornerRadiiOf(sides);
  const straights: Straight[] = [];
  const pieces: Piece[] = [];
  let length: number = 0;
  sides.forEach((side: Side, index: number): void => {
    const nextRadius: number = radii[(index + 1) % radii.length]!;
    const straight: Straight = straightOfSide({ startDistance: length, side, cornerPoint: points[index]!, radius: radii[index]!, nextRadius });
    straights.push(straight);
    pieces.push(straight);
    length += straight.length;

    const turnPiece: Piece = quarterTurn({ startDistance: length, side, nextSide: sides[(index + 1) % sides.length]!, end: points[(index + 1) % points.length]!, radius: nextRadius });
    pieces.push(turnPiece);
    length += turnPiece.length;
  });
  return { straights, pieces, length };
}

function pointAlong({ pieces, length }: TrackPieces, distance: number): PathPoint {
  const distanceAlong: number = ((distance % length) + length) % length;
  const piece: Piece = pieces.find((each: Piece): boolean => distanceAlong < each.startDistance + each.length) ?? pieces[0]!;
  return piece.at(Math.max(0, distanceAlong - piece.startDistance));
}

function distanceOfNearest(straights: Straight[], point: Point): number {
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
}

/** `cornerPoints` are those of the centre line, in tiles, in the order a train runs them. */
export function trackPath(cornerPoints: Point[]): TrackPath {
  const trackPieces: TrackPieces = piecesOfTrack(cornerPoints.map(({ x, y }: Point): Point => ({ x: x * TILE, y: y * TILE })));
  return {
    length: trackPieces.length,
    at: (distance: number): PathPoint => pointAlong(trackPieces, distance),
    distanceOf: (point: Point): number => distanceOfNearest(trackPieces.straights, point),
  };
}
