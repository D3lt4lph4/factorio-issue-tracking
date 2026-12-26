import { describe, expect, it } from "vitest";
import type { Point } from "../layout/geometry";
import { pathLength, pointAlong } from "./pathPoint";

const FIRST_LEG_LENGTH: number = 3;
const SECOND_LEG_LENGTH: number = 4;
/** Right, then down. */
const path: Point[] = [
  { x: 0, y: 0 },
  { x: FIRST_LEG_LENGTH, y: 0 },
  { x: FIRST_LEG_LENGTH, y: SECOND_LEG_LENGTH },
];

describe("pathPoint", (): void => {
  it("measures the whole length of a path", (): void => {
    expect(pathLength(path)).toBe(FIRST_LEG_LENGTH + SECOND_LEG_LENGTH);
  });

  describe("the point along a path", (): void => {
    const out: Point = { x: -1, y: -1 };

    it("is written into the given point", (): void => {
      const halfTheFirstLeg: number = FIRST_LEG_LENGTH / 2;
      expect(pointAlong(path, halfTheFirstLeg, out)).toBe(out);
      expect(out).toEqual({ x: halfTheFirstLeg, y: 0 });
    });

    it("follows the path round its corners", (): void => {
      const downTheSecondLeg: number = 2;
      expect(pointAlong(path, FIRST_LEG_LENGTH + downTheSecondLeg, out)).toEqual({ x: FIRST_LEG_LENGTH, y: downTheSecondLeg });
    });

    it("is clamped to the ends of the path", (): void => {
      const BEFORE_THE_START: number = -2;
      const PAST_THE_END: number = 99;
      expect(pointAlong(path, BEFORE_THE_START, out)).toEqual({ x: 0, y: 0 });
      expect(pointAlong(path, PAST_THE_END, out)).toEqual({ x: FIRST_LEG_LENGTH, y: SECOND_LEG_LENGTH });
    });
  });
});
