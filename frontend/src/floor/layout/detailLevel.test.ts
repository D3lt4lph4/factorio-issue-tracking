import { describe, expect, it } from "vitest";
import { DETAILED_ABOVE_PIXELS_PER_TILE, detailLevel, SIMPLIFIED_BELOW_PIXELS_PER_TILE, settledPixelsPerTile } from "./detailLevel";

const SIMPLIFIED_LEVEL: number = 0;
const DETAILED_LEVEL: number = 1;
const ZOOMED_FAR_OUT_PIXELS_PER_TILE: number = 4;
const ZOOMED_FAR_IN_PIXELS_PER_TILE: number = 80;

describe("detailLevel", (): void => {
  describe("outside the blend", (): void => {
    it("is simplified at the lower threshold and further out", (): void => {
      expect(detailLevel(ZOOMED_FAR_OUT_PIXELS_PER_TILE)).toBe(SIMPLIFIED_LEVEL);
      expect(detailLevel(SIMPLIFIED_BELOW_PIXELS_PER_TILE)).toBe(SIMPLIFIED_LEVEL);
    });

    it("is detailed at the upper threshold and further in", (): void => {
      expect(detailLevel(DETAILED_ABOVE_PIXELS_PER_TILE)).toBe(DETAILED_LEVEL);
      expect(detailLevel(ZOOMED_FAR_IN_PIXELS_PER_TILE)).toBe(DETAILED_LEVEL);
    });
  });

  describe("between the two thresholds", (): void => {
    it("is half detailed in the middle", (): void => {
      const middle: number = (SIMPLIFIED_BELOW_PIXELS_PER_TILE + DETAILED_ABOVE_PIXELS_PER_TILE) / 2;
      expect(detailLevel(middle)).toBeCloseTo(0.5);
    });

    it("grows by small steps as the view zooms in, never back", (): void => {
      const ZOOM_STEP_COUNT: number = 40;
      const LARGEST_STEP_OF_DETAIL: number = 0.06;
      let previousDetailShare: number = SIMPLIFIED_LEVEL;
      const step: number = (DETAILED_ABOVE_PIXELS_PER_TILE - SIMPLIFIED_BELOW_PIXELS_PER_TILE) / ZOOM_STEP_COUNT;
      for (let pixels: number = SIMPLIFIED_BELOW_PIXELS_PER_TILE; pixels <= DETAILED_ABOVE_PIXELS_PER_TILE; pixels += step) {
        const detailShare: number = detailLevel(pixels);
        expect(detailShare).toBeGreaterThanOrEqual(previousDetailShare);
        expect(detailShare - previousDetailShare).toBeLessThan(LARGEST_STEP_OF_DETAIL);
        previousDetailShare = detailShare;
      }
    });
  });

  describe("settledPixelsPerTile", (): void => {
    it("moves a zoom inside the blend to the simplified side", (): void => {
      expect(settledPixelsPerTile(DETAILED_ABOVE_PIXELS_PER_TILE - 1)).toBe(SIMPLIFIED_BELOW_PIXELS_PER_TILE);
      expect(settledPixelsPerTile(SIMPLIFIED_BELOW_PIXELS_PER_TILE + 1)).toBe(SIMPLIFIED_BELOW_PIXELS_PER_TILE);
      expect(detailLevel(settledPixelsPerTile(SIMPLIFIED_BELOW_PIXELS_PER_TILE + 1))).toBe(SIMPLIFIED_LEVEL);
    });

    it("keeps a zoom outside the blend", (): void => {
      const BELOW_THE_BLEND_PIXELS_PER_TILE: number = 10;
      const ABOVE_THE_BLEND_PIXELS_PER_TILE: number = 40;
      expect(settledPixelsPerTile(BELOW_THE_BLEND_PIXELS_PER_TILE)).toBe(BELOW_THE_BLEND_PIXELS_PER_TILE);
      expect(settledPixelsPerTile(ABOVE_THE_BLEND_PIXELS_PER_TILE)).toBe(ABOVE_THE_BLEND_PIXELS_PER_TILE);
    });
  });
});
