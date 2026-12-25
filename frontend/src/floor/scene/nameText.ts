// The name of one thing standing on the floor, such as a storage or an ore patch, written above it or below it.
import type { Text } from "pixi.js";
import { floorText } from "./floorText";
import { textColour } from "./floorPalette";

const NAME_FONT_SIZE = 16;
/** From the left side of the thing. */
export const NAME_OFFSET_X = 1;
/** From the bottom of the name to the top of the thing. */
export const GAP_UNDER_NAME = 4;

/** Positioned by its bottom left corner. */
export function nameText(): Text {
  const text = floorText({ size: NAME_FONT_SIZE, colour: textColour.strong, weight: "600" });
  text.anchor.set(0, 1);
  return text;
}
