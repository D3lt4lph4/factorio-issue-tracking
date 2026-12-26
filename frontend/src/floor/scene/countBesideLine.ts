// The count on the small things beside a line, its parked tanks and its spilled items, and the "of <total>" under it while a filter is on.
import type { Text } from "pixi.js";
import { CENTRE_ANCHOR_SHARE } from "./centreAnchor";
import { floorText } from "./floorText";
import { textColour } from "./floorPalette";

const COUNT_FONT_SIZE: number = 20;
const OF_TOTAL_FONT_SIZE: number = 10;
/** From the middle of the count to the top of the "of <total>" under it. */
export const OF_TOTAL_BESIDE_LINE_OFFSET_Y: number = 9;

/** Centred on its position. */
export function countBesideLineText(): Text {
  const text: Text = floorText({ size: COUNT_FONT_SIZE, colour: textColour.strong, weight: "700" });
  text.anchor.set(CENTRE_ANCHOR_SHARE);
  return text;
}

/** Positioned by the middle of its top. */
export function ofTotalBesideLineText(): Text {
  const text: Text = floorText({ size: OF_TOTAL_FONT_SIZE, colour: textColour.strong, weight: "600" });
  text.anchor.set(CENTRE_ANCHOR_SHARE, 0);
  return text;
}
