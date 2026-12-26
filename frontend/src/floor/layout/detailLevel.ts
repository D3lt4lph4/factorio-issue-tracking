// How much of the detailed floor to show at a zoom: 1 = detailed (machines, items, small labels), 0 = simplified (big state blocks and names), blended in between.

/** Below this many screen pixels per tile the floor is simplified; above the second it is detailed. */
export const SIMPLIFIED_BELOW_PIXELS_PER_TILE: number = 18;
export const DETAILED_ABOVE_PIXELS_PER_TILE: number = 24;

/** `pixelsPerTile` is the tile size on screen. Smooth (no jump) across the band between the thresholds. */
export function detailLevel(pixelsPerTile: number): number {
  const shareOfBlend: number = Math.min(1, Math.max(0, (pixelsPerTile - SIMPLIFIED_BELOW_PIXELS_PER_TILE) / (DETAILED_ABOVE_PIXELS_PER_TILE - SIMPLIFIED_BELOW_PIXELS_PER_TILE)));
  return shareOfBlend * shareOfBlend * (3 - 2 * shareOfBlend);
}

/**
 * A zoom chosen by the view itself (on opening, "Go to") should not stop half-way between the two levels, where both show faintly:
 * inside the band it moves out to the simplified edge, so everything it meant to show stays in view.
 */
export function settledPixelsPerTile(pixelsPerTile: number): number {
  return pixelsPerTile > SIMPLIFIED_BELOW_PIXELS_PER_TILE && pixelsPerTile < DETAILED_ABOVE_PIXELS_PER_TILE ? SIMPLIFIED_BELOW_PIXELS_PER_TILE : pixelsPerTile;
}
