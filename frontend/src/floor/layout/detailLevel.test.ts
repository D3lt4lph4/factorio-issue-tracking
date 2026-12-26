import { describe, expect, it } from "vitest";
import { DETAILED_ABOVE_PIXELS_PER_TILE, detailLevel, SIMPLIFIED_BELOW_PIXELS_PER_TILE, settledPixelsPerTile } from "./detailLevel";

describe("detailLevel", () => {
  describe("outside the blend", () => {
    it("is simplified when zoomed far out", () => {
      expect(detailLevel(4)).toBe(0);
      expect(detailLevel(SIMPLIFIED_BELOW_PIXELS_PER_TILE)).toBe(0);
    });

    it("is detailed when zoomed in", () => {
      expect(detailLevel(DETAILED_ABOVE_PIXELS_PER_TILE)).toBe(1);
      expect(detailLevel(80)).toBe(1);
    });
  });

  describe("between the two thresholds", () => {
    it("is half detailed in the middle", () => {
      const middle: number = (SIMPLIFIED_BELOW_PIXELS_PER_TILE + DETAILED_ABOVE_PIXELS_PER_TILE) / 2;
      expect(detailLevel(middle)).toBeCloseTo(0.5);
    });

    it("grows by small steps, never back", () => {
      let previousDetailShare: number = 0;
      const step: number = (DETAILED_ABOVE_PIXELS_PER_TILE - SIMPLIFIED_BELOW_PIXELS_PER_TILE) / 40;
      for (let pixels: number = SIMPLIFIED_BELOW_PIXELS_PER_TILE; pixels <= DETAILED_ABOVE_PIXELS_PER_TILE; pixels += step) {
        const detailShare: number = detailLevel(pixels);
        expect(detailShare).toBeGreaterThanOrEqual(previousDetailShare);
        expect(detailShare - previousDetailShare).toBeLessThan(0.06);
        previousDetailShare = detailShare;
      }
    });
  });

  describe("settledPixelsPerTile", () => {
    it("moves a zoom inside the blend to the simplified side", () => {
      expect(settledPixelsPerTile(DETAILED_ABOVE_PIXELS_PER_TILE - 1)).toBe(SIMPLIFIED_BELOW_PIXELS_PER_TILE);
      expect(settledPixelsPerTile(SIMPLIFIED_BELOW_PIXELS_PER_TILE + 1)).toBe(SIMPLIFIED_BELOW_PIXELS_PER_TILE);
      expect(detailLevel(settledPixelsPerTile(SIMPLIFIED_BELOW_PIXELS_PER_TILE + 1))).toBe(0);
    });

    it("keeps a zoom outside the blend", () => {
      expect(settledPixelsPerTile(10)).toBe(10);
      expect(settledPixelsPerTile(40)).toBe(40);
    });
  });
});
