// Measuring a travel path (a polyline in tiles) and finding the point a given distance along it, without allocating, for use every frame.
import type { Point } from "../layout/geometry";

export function pathLength(pathPoints: readonly Point[]): number {
  let length: number = 0;
  for (let index: number = 1; index < pathPoints.length; index += 1) {
    length += Math.hypot(pathPoints[index]!.x - pathPoints[index - 1]!.x, pathPoints[index]!.y - pathPoints[index - 1]!.y);
  }
  return length;
}

/** Writes into `reusedPoint` the point `distance` along `pathPoints` (clamped to its ends) and returns `reusedPoint`. */
export function pointAlong(pathPoints: readonly Point[], distance: number, reusedPoint: Point): Point {
  const firstPoint: Point | undefined = pathPoints[0];
  if (!firstPoint) {
    return reusedPoint;
  }
  let remainingDistance: number = Math.max(0, distance);
  for (let index: number = 1; index < pathPoints.length; index += 1) {
    const fromPoint: Point = pathPoints[index - 1]!;
    const toPoint: Point = pathPoints[index]!;
    const segmentLength: number = Math.hypot(toPoint.x - fromPoint.x, toPoint.y - fromPoint.y);
    if (remainingDistance <= segmentLength && segmentLength > 0) {
      const shareOfSegment: number = remainingDistance / segmentLength;
      reusedPoint.x = fromPoint.x + (toPoint.x - fromPoint.x) * shareOfSegment;
      reusedPoint.y = fromPoint.y + (toPoint.y - fromPoint.y) * shareOfSegment;
      return reusedPoint;
    }
    remainingDistance -= segmentLength;
  }
  const lastPoint: Point = pathPoints[pathPoints.length - 1]!;
  reusedPoint.x = lastPoint.x;
  reusedPoint.y = lastPoint.y;
  return reusedPoint;
}
