import { describe, expect, it } from "vitest";
import type { Point } from "../layout/geometry";
import { pathLength, pointAlong } from "./pathPoint";

const path: Point[] = [
  { x: 0, y: 0 },
  { x: 3, y: 0 },
  { x: 3, y: 4 },
];

describe("pathPoint", () => {
  it("measures the whole length of a path", () => {
    expect(pathLength(path)).toBe(7);
  });

  describe("the point along a path", () => {
    const out: Point = { x: -1, y: -1 };

    it("is written into the given point", () => {
      expect(pointAlong(path, 1.5, out)).toBe(out);
      expect(out).toEqual({ x: 1.5, y: 0 });
    });

    it("follows the path round its corners", () => {
      expect(pointAlong(path, 5, out)).toEqual({ x: 3, y: 2 });
    });

    it("is clamped to the ends of the path", () => {
      expect(pointAlong(path, -2, out)).toEqual({ x: 0, y: 0 });
      expect(pointAlong(path, 99, out)).toEqual({ x: 3, y: 4 });
    });
  });
});
