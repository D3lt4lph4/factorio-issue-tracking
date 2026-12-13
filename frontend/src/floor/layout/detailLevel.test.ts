import { describe, expect, it } from "vitest";
import { DETAILED_ABOVE, detailLevel, SIMPLIFIED_BELOW, settledPixelsPerTile } from "./detailLevel";

describe("detailLevel", () => {
  it("is simplified when zoomed far out and detailed when zoomed in", () => {
    expect(detailLevel(4)).toBe(0);
    expect(detailLevel(SIMPLIFIED_BELOW)).toBe(0);
    expect(detailLevel(DETAILED_ABOVE)).toBe(1);
    expect(detailLevel(80)).toBe(1);
  });

  it("blends smoothly and steadily in between", () => {
    const middle = (SIMPLIFIED_BELOW + DETAILED_ABOVE) / 2;
    expect(detailLevel(middle)).toBeCloseTo(0.5);
    let previous = 0;
    const step = (DETAILED_ABOVE - SIMPLIFIED_BELOW) / 40;
    for (let pixels = SIMPLIFIED_BELOW; pixels <= DETAILED_ABOVE; pixels += step) {
      const level = detailLevel(pixels);
      expect(level).toBeGreaterThanOrEqual(previous);
      expect(level - previous).toBeLessThan(0.06);
      previous = level;
    }
  });

  it("settles a zoom the view picks outside the blend, on the simplified side", () => {
    expect(settledPixelsPerTile(DETAILED_ABOVE - 1)).toBe(SIMPLIFIED_BELOW);
    expect(settledPixelsPerTile(SIMPLIFIED_BELOW + 1)).toBe(SIMPLIFIED_BELOW);
    expect(detailLevel(settledPixelsPerTile(SIMPLIFIED_BELOW + 1))).toBe(0);
    expect(settledPixelsPerTile(10)).toBe(10);
    expect(settledPixelsPerTile(40)).toBe(40);
  });
});
