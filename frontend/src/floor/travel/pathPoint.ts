// Measuring a travel path (a polyline in tiles) and finding the point a given distance along it, without allocating, for use every frame.
import type { Point } from "../layout/geometry";

export function pathLength(pathPoints: readonly Point[]): number {
  let length = 0;
  for (let index = 1; index < pathPoints.length; index += 1) {
    length += Math.hypot(pathPoints[index]!.x - pathPoints[index - 1]!.x, pathPoints[index]!.y - pathPoints[index - 1]!.y);
  }
  return length;
}

/** Writes into `reusedPoint` the point `distance` along `pathPoints` (clamped to its ends) and returns `reusedPoint`. */
export function pointAlong(pathPoints: readonly Point[], distance: number, reusedPoint: Point): Point {
  const firstPoint = pathPoints[0];
  if (!firstPoint) {
    return reusedPoint;
  }
  let remainingDistance = Math.max(0, distance);
  for (let index = 1; index < pathPoints.length; index += 1) {
    const fromPoint = pathPoints[index - 1]!;
    const toPoint = pathPoints[index]!;
    const segmentLength = Math.hypot(toPoint.x - fromPoint.x, toPoint.y - fromPoint.y);
    if (remainingDistance <= segmentLength && segmentLength > 0) {
      const shareOfSegment = remainingDistance / segmentLength;
      reusedPoint.x = fromPoint.x + (toPoint.x - fromPoint.x) * shareOfSegment;
      reusedPoint.y = fromPoint.y + (toPoint.y - fromPoint.y) * shareOfSegment;
      return reusedPoint;
    }
    remainingDistance -= segmentLength;
  }
  const lastPoint = pathPoints[pathPoints.length - 1]!;
  reusedPoint.x = lastPoint.x;
  reusedPoint.y = lastPoint.y;
  return reusedPoint;
}
