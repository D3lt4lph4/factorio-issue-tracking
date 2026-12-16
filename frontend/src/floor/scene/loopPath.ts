// The closed way a train follows around the base: a rectangle with rounded corners, travelled along its bottom side from left
// to right, then up its right side, back along the top and down the left side. Pure geometry: no drawing.

export interface PathPoint {
  x: number;
  y: number;
  /** The direction of travel, in radians: 0 heads right, a quarter turn less heads up. */
  angle: number;
}

export interface LoopPath {
  length: number;
  /** The point `distance` along the loop from the left end of its bottom side; any distance, the loop wraps. */
  at(distance: number): PathPoint;
}

export function loopPath(left: number, top: number, right: number, bottom: number, radius: number): LoopPath {
  const across = right - left - 2 * radius;
  const up = bottom - top - 2 * radius;
  const arc = (Math.PI / 2) * radius;
  // The centres of the four corners, in the order they are travelled.
  const corners = [
    { x: right - radius, y: bottom - radius },
    { x: right - radius, y: top + radius },
    { x: left + radius, y: top + radius },
    { x: left + radius, y: bottom - radius },
  ];
  // Where each straight side starts and which way it heads.
  const sides = [
    { x: left + radius, y: bottom, dx: 1, dy: 0, length: across },
    { x: right, y: bottom - radius, dx: 0, dy: -1, length: up },
    { x: right - radius, y: top, dx: -1, dy: 0, length: across },
    { x: left, y: top + radius, dx: 0, dy: 1, length: up },
  ];
  const length = 2 * across + 2 * up + 4 * arc;
  return {
    length,
    at(distance: number): PathPoint {
      let left_ = ((distance % length) + length) % length;
      for (let index = 0; index < 4; index += 1) {
        const side = sides[index]!;
        if (left_ <= side.length) {
          return { x: side.x + side.dx * left_, y: side.y + side.dy * left_, angle: Math.atan2(side.dy, side.dx) };
        }
        left_ -= side.length;
        if (left_ <= arc) {
          // Around the corner, a quarter turn to the left of the direction of travel.
          const theta = Math.PI / 2 - index * (Math.PI / 2) - left_ / radius;
          const corner = corners[index]!;
          return { x: corner.x + radius * Math.cos(theta), y: corner.y + radius * Math.sin(theta), angle: theta - Math.PI / 2 };
        }
        left_ -= arc;
      }
      return { x: sides[0]!.x, y: sides[0]!.y, angle: 0 };
    },
  };
}
