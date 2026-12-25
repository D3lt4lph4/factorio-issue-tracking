// The texts that a line's rocket silo and its train platform both show: the count of what is carried in large figures, the name of the rocket
// or the train as a caption under it, and the last launch or departure; and, at the end of a column, the places of its name and of that last one.
import type { Text } from "pixi.js";
import { BELT_WIDTH } from "../layout/floorMeasures";
import type { ColumnLayout, SiloLayout } from "../layout/line/lineLayout";
import { CENTRE_ANCHOR_SHARE } from "./centreAnchor";
import { capitalised } from "./capitalised";
import { fitName } from "./fitName";
import { floorText } from "./floorText";
import { textColour, TILE } from "./floorPalette";
import { GAP_BESIDE_COLUMN_EDGE, GAP_UNDER_NAME } from "./nameText";

export const SILO_COUNT_FONT_SIZE = 36;
/** On a column, from the edge of the last belt to the name of the platform or silo, written beside it. */
const NAME_GAP_BESIDE_BELT = 6;
/** On a column flowing up, from the bottom of the platform or silo to the bottom of its name. */
const NAME_BOTTOM_DISTANCE_UNDER_SLAB = 20;
const LAST_LAUNCH_GAP_BESIDE_SLAB = 8;
/** On a column the last launch or departure is wrapped to this width: beyond it are the frame of the group, the wall or the next column. */
const LAST_LAUNCH_WIDTH_ON_COLUMN = 64;
/** On a column, from the end of the slab beside the track to the last launch or departure. */
const LAST_LAUNCH_OFFSET_FROM_TRACK_SIDE = 4;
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

/**
 * Writes the name of the platform or silo of a column, and places it and its last launch or departure, positioned from the top left corner of the
 * platform or silo. The name is beside the end of the belt, right of it, for the track is on the other side; the last launch is right
 * of the platform or silo, from the side of the track.
 */
export function placeTextsOnColumn({ nameText, lastLaunchText, siloLayout, columnLayout }: {
  nameText: Text;
  lastLaunchText: Text;
  siloLayout: SiloLayout;
  columnLayout: ColumnLayout;
}): void {
  const { rect: siloRect } = siloLayout;
  const slabHeight = siloRect.h * TILE;
  const nameX = (columnLayout.x + BELT_WIDTH / 2 - siloRect.x) * TILE + NAME_GAP_BESIDE_BELT;
  const columnRightX = (columnLayout.right - siloRect.x) * TILE;
  fitName({ nameText, name: capitalised(siloLayout.label), roomWidth: columnRightX - GAP_BESIDE_COLUMN_EDGE - nameX });

  lastLaunchText.style.wordWrap = true;
  lastLaunchText.style.wordWrapWidth = LAST_LAUNCH_WIDTH_ON_COLUMN;
  lastLaunchText.style.breakWords = true;
  // A title of many words is written smaller, so as not to be higher than the slab.
  lastLaunchText.scale.set(Math.min(1, (slabHeight - LAST_LAUNCH_OFFSET_FROM_TRACK_SIDE) / lastLaunchText.getLocalBounds().height));
  const lastLaunchX = siloRect.w * TILE + LAST_LAUNCH_GAP_BESIDE_SLAB;

  if (columnLayout.flow === "up") {
    nameText.position.set(nameX, slabHeight + NAME_BOTTOM_DISTANCE_UNDER_SLAB);
    lastLaunchText.anchor.set(0, 0);
    lastLaunchText.position.set(lastLaunchX, LAST_LAUNCH_OFFSET_FROM_TRACK_SIDE);
  } else {
    nameText.position.set(nameX, -GAP_UNDER_NAME);
    lastLaunchText.anchor.set(0, 1);
    lastLaunchText.position.set(lastLaunchX, slabHeight - LAST_LAUNCH_OFFSET_FROM_TRACK_SIDE);
  }
}
