// The two outlines drawn around a thing the user can tap: a bright one while it is selected, a fainter one while the pointer is over it.
import type { Graphics } from "pixi.js";
import { hoverColour, selectionColour } from "./floorPalette";

const SELECTION_OUTLINE_THICKNESS: number = 3;
const HOVER_OUTLINE_THICKNESS: number = 2;
const HOVER_OUTLINE_OPACITY: number = 0.75;

/** The room left between a thing and each of its outlines. */
interface OutlineGaps {
  selectionGap: number;
  hoverGap: number;
}

const OUTLINE_GAPS: OutlineGaps = { selectionGap: 7, hoverGap: 6 };
/** For the small things beside a line: its parked tanks and its spilled items. */
export const CLOSE_OUTLINE_GAPS: OutlineGaps = { selectionGap: 5, hoverGap: 4 };

interface Outlines {
  selectionOutline: Graphics;
  hoverOutline: Graphics;
}

function strokeOutlines({ selectionOutline, hoverOutline }: Outlines): void {
  selectionOutline.stroke({ width: SELECTION_OUTLINE_THICKNESS, color: selectionColour });
  hoverOutline.stroke({ width: HOVER_OUTLINE_THICKNESS, color: hoverColour, alpha: HOVER_OUTLINE_OPACITY });
}

/** Around a box of `width` × `height` whose top left corner is at 0, 0; `cornerRadius` is the outlines' own. */
export function outlineBox(
  outlines: Outlines,
  { width, height, cornerRadius, outlineGaps = OUTLINE_GAPS }: { width: number; height: number; cornerRadius: number; outlineGaps?: OutlineGaps },
): void {
  const { selectionGap, hoverGap }: OutlineGaps = outlineGaps;
  outlines.selectionOutline.clear().roundRect(-selectionGap, -selectionGap, width + 2 * selectionGap, height + 2 * selectionGap, cornerRadius);
  outlines.hoverOutline.clear().roundRect(-hoverGap, -hoverGap, width + 2 * hoverGap, height + 2 * hoverGap, cornerRadius);
  strokeOutlines(outlines);
}

/** Around a disc of `radius` that touches the axes: its centre is at `radius`, `radius`. */
export function outlineDisc(outlines: Outlines, radius: number): void {
  outlines.selectionOutline.clear().circle(radius, radius, radius + OUTLINE_GAPS.selectionGap);
  outlines.hoverOutline.clear().circle(radius, radius, radius + OUTLINE_GAPS.hoverGap);
  strokeOutlines(outlines);
}
