// The way a line runs, and the only place that turns distances along and across that way into places on the floor.
import type { Point, Rect, Size } from "../geometry";

/** The way a line runs, from its storage or first belt to its silo or platform. */
export type Flow = "east" | "south" | "north";

/** Where a line lies on the floor: every part of it is placed from this axis. */
export interface LineAxis {
  flow: Flow;
  /** The centre line of its belts: a y for a line flowing east, an x for the others. */
  centreLine: number;
  /** Where the first part of the line starts: an x for a line flowing east, a y for the others. */
  startPosition: number;
}

/** Where a part of a line lies, whichever way the line flows. */
export interface PlaceOnAxis {
  /** Along the flow, from the start of the line to the start of the part. */
  distanceFromStart: number;
  /**
   * Across the flow, from the centre line to the nearer-to-zero edge of the part: its top on a line flowing east, its left on the
   * others. Negative above or left of the centre line. It is never mirrored: right is right, flowing south or north.
   */
  offsetFromCentreLine: number;
}

/** How much of the line a part takes. The part keeps its own width and height whichever way the line flows; only a belt is turned. */
export function lengthAlongFlow(flow: Flow, size: Size): number {
  return flow === "east" ? size.width : size.height;
}

/** The place of a part whose middle is on the centre line. */
export function placeOnCentreLine(flow: Flow, size: Size, distanceFromStart: number): PlaceOnAxis {
  const widthAcrossFlow: number = flow === "east" ? size.height : size.width;
  return { distanceFromStart, offsetFromCentreLine: -widthAcrossFlow / 2 };
}

/** The point of the floor at a distance along the flow and an offset across it. */
export function pointOnAxis(lineAxis: LineAxis, { distanceFromStart, offsetFromCentreLine }: PlaceOnAxis): Point {
  const { flow, centreLine, startPosition }: LineAxis = lineAxis;
  if (flow === "east") {
    return { x: startPosition + distanceFromStart, y: centreLine + offsetFromCentreLine };
  }
  if (flow === "south") {
    return { x: centreLine + offsetFromCentreLine, y: startPosition + distanceFromStart };
  }
  return { x: centreLine + offsetFromCentreLine, y: startPosition - distanceFromStart };
}

/** The ground a part of a line covers. */
export function rectOnAxis(lineAxis: LineAxis, size: Size, placeOnAxis: PlaceOnAxis): Rect {
  const { x, y }: Point = pointOnAxis(lineAxis, placeOnAxis);
  // On a line flowing north the part starts at its bottom.
  const top: number = lineAxis.flow === "north" ? y - size.height : y;
  return { x, y: top, w: size.width, h: size.height };
}
