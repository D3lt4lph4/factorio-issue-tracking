// Points, sizes and rectangles on the tile grid, and the two tests made on rectangles. No knowledge of what is drawn.

export interface Point {
  x: number;
  y: number;
}

export interface Size {
  width: number;
  height: number;
}

/** `x`, `y` is the top-left corner. */
export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export function contains(rect: Rect, point: Point, tolerance: number = 0): boolean {
  return (
    point.x >= rect.x - tolerance &&
    point.x <= rect.x + rect.w + tolerance &&
    point.y >= rect.y - tolerance &&
    point.y <= rect.y + rect.h + tolerance
  );
}

/** True when the two rectangles share more than an edge. */
export function overlaps(rect: Rect, otherRect: Rect): boolean {
  const epsilon: number = 1e-9;
  return (
    rect.x < otherRect.x + otherRect.w - epsilon &&
    otherRect.x < rect.x + rect.w - epsilon &&
    rect.y < otherRect.y + otherRect.h - epsilon &&
    otherRect.y < rect.y + rect.h - epsilon
  );
}
