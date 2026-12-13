import { describe, expect, it } from "vitest";
import { pathLength, pointAlong } from "./pathPoint";

const path = [
  { x: 0, y: 0 },
  { x: 3, y: 0 },
  { x: 3, y: 4 },
];

describe("pathPoint", () => {
  it("measures a polyline", () => {
    expect(pathLength(path)).toBe(7);
  });

  it("finds points along it, clamped to its ends, written into the given point", () => {
    const out = { x: -1, y: -1 };
    expect(pointAlong(path, 1.5, out)).toBe(out);
    expect(out).toEqual({ x: 1.5, y: 0 });
    expect(pointAlong(path, 5, out)).toEqual({ x: 3, y: 2 });
    expect(pointAlong(path, -2, out)).toEqual({ x: 0, y: 0 });
    expect(pointAlong(path, 99, out)).toEqual({ x: 3, y: 4 });
  });
});
