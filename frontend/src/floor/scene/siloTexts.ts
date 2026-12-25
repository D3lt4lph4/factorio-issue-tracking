// The texts that a line's rocket silo and its train platform both show: the count of what is carried in large figures, the name of the rocket
// or the train as a caption under it, and the last launch or departure; and, at the end of a column, where its name and that last one keep off the track.
import type { Text } from "pixi.js";
import { CENTRE_ANCHOR_SHARE } from "./centreAnchor";
import { floorText } from "./floorText";
import { textColour } from "./floorPalette";

export const SILO_COUNT_FONT_SIZE = 36;
/** The track is under the platform or silo of a column flowing down and above that of one flowing up: its name is on the other side. */
export const NAME_BOTTOM_DISTANCE_UNDER_SLAB = 20;
/** The last launch or departure is written right of the platform or silo of a column. */
export const LAST_LAUNCH_GAP_BESIDE_SLAB = 8;
/** From the top of the slab to the top of that text, when the track is above. */
export const LAST_LAUNCH_OFFSET_FROM_TOP = 4;
const CAPTION_FONT_SIZE = 11;
const LAST_LAUNCH_FONT_SIZE = 12;

/** Centred on its position. */
export function siloCountText(): Text {
  const text = floorText({ size: SILO_COUNT_FONT_SIZE, colour: textColour.strong, weight: "700" });
  text.anchor.set(CENTRE_ANCHOR_SHARE);
  return text;
}

/** Positioned by the middle of its top. */
export function siloCaptionText(): Text {
  const text = floorText({ size: CAPTION_FONT_SIZE, colour: textColour.muted, weight: "600", align: "center" });
  text.anchor.set(CENTRE_ANCHOR_SHARE, 0);
  return text;
}

export function lastLaunchText(): Text {
  return floorText({ size: LAST_LAUNCH_FONT_SIZE, colour: textColour.muted });
}
