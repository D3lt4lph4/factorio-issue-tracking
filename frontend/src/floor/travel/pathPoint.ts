// Measuring a travel path (a polyline in tiles) and finding the point a given distance along it, without allocating, for use every frame.
import type { Point } from "../layout/geometry";

export function pathLength(path: readonly Point[]): number {
  let length = 0;
  for (let index = 1; index < path.length; index += 1) {
    length += Math.hypot(path[index]!.x - path[index - 1]!.x, path[index]!.y - path[index - 1]!.y);
  }
  return length;
}

/** Writes into `out` the point `distance` along `path` (clamped to its ends) and returns `out`. */
export function pointAlong(path: readonly Point[], distance: number, out: Point): Point {
  const first = path[0];
  if (!first) {
    return out;
  }
  let remaining = Math.max(0, distance);
  for (let index = 1; index < path.length; index += 1) {
    const from = path[index - 1]!;
    const to = path[index]!;
    const segment = Math.hypot(to.x - from.x, to.y - from.y);
    if (remaining <= segment && segment > 0) {
      const t = remaining / segment;
      out.x = from.x + (to.x - from.x) * t;
      out.y = from.y + (to.y - from.y) * t;
      return out;
    }
    remaining -= segment;
  }
  const last = path[path.length - 1]!;
  out.x = last.x;
  out.y = last.y;
  return out;
}
