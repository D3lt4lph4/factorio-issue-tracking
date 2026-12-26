// The texts that a line's rocket silo and its train platform both show: the count of what is carried in large figures, the name of the rocket
// or the train as a caption under it, and the last launch or departure; and, at the end of a column, the places of its name and of that last one.
import type { Text } from "pixi.js";
import type { Rocket } from "../../api/generated/Rocket";
import { FactoryFlow } from "../../api/servedList/FactoryFlow";
import { Shipping } from "../../api/servedList/Shipping";
import { launchName } from "../../silo/rocketWords";
import type { Rect } from "../layout/geometry";
import type { ColumnLayout, SiloLayout } from "../layout/line/lineLayout";
import { CENTRE_ANCHOR_SHARE } from "./centreAnchor";
import { capitalised } from "./capitalised";
import { floorText } from "./floorText";
import { textColour, TILE } from "./floorPalette";
import { writeNameBesideBelt } from "./nameBesideBelt";
import { GAP_UNDER_NAME } from "./nameText";
import { writeBesideColumnPart } from "./textBesideColumnPart";

export const SILO_COUNT_FONT_SIZE: number = 36;
/** On a column flowing up, from the bottom of the platform or silo to the bottom of its name. */
const NAME_BOTTOM_DISTANCE_UNDER_SLAB: number = 20;
const LAST_LAUNCH_GAP_BESIDE_SLAB: number = 8;
/** On a column, from the end of the slab beside the track to the last launch or departure. */
const LAST_LAUNCH_OFFSET_FROM_TRACK_SIDE: number = 4;
const CAPTION_FONT_SIZE: number = 11;
const LAST_LAUNCH_FONT_SIZE: number = 12;
/** Between the colon after a rocket and its count, which stay on one line. */
const NO_BREAK_SPACE: string = "\u00a0";

/** Centred on its position. */
export function siloCountText(): Text {
  const text: Text = floorText({ size: SILO_COUNT_FONT_SIZE, colour: textColour.strong, weight: "700" });
  text.anchor.set(CENTRE_ANCHOR_SHARE);
  return text;
}

/** Positioned by the middle of its top. */
export function siloCaptionText(): Text {
  const text: Text = floorText({ size: CAPTION_FONT_SIZE, colour: textColour.muted, weight: "600", align: "center" });
  text.anchor.set(CENTRE_ANCHOR_SHARE, 0);
  return text;
}

export function lastLaunchText(): Text {
  return floorText({ size: LAST_LAUNCH_FONT_SIZE, colour: textColour.muted });
}

/**
 * Writes the name of the platform or silo of a column and its last launch or departure, positioned from the top left corner of the
 * platform or silo. The name is beside the end of the belt, right of it, for the track is on the other side; the last launch is right
 * of the platform or silo, from the side of the track.
 */
export function writeTextsOnColumn({ nameText, lastLaunchText, siloLayout, columnLayout }: {
  nameText: Text;
  lastLaunchText: Text;
  siloLayout: SiloLayout;
  columnLayout: ColumnLayout;
}): void {
  const { rect: siloRect }: SiloLayout = siloLayout;
  const slabHeight: number = siloRect.h * TILE;
  const flowsUp: boolean = columnLayout.flow === FactoryFlow.Up;
  writeNameBesideBelt({
    nameText,
    name: capitalised(siloLayout.label),
    partRect: siloRect,
    columnLayout,
    nameBottomY: flowsUp ? slabHeight + NAME_BOTTOM_DISTANCE_UNDER_SLAB : -GAP_UNDER_NAME,
  });

  writeLastLaunch(lastLaunchText, siloLayout);
  placeLastLaunch(lastLaunchText, { siloRect, flowsUp });
}

/** The last rocket or train that left, kept within the slab's height; empty before the first one. */
function writeLastLaunch(lastLaunchText: Text, { rect, silo, vehicle }: SiloLayout): void {
  const lastRocket: Rocket | undefined = silo.launched_rockets[0];
  if (lastRocket) {
    writeBesideColumnPart({
      text: lastLaunchText,
      words: launchName(lastRocket, vehicle === Shipping.Train ? "Departed" : "Launched"),
      keptEnd: `:${NO_BREAK_SPACE}${lastRocket.work_item_count}`,
      roomHeight: rect.h * TILE - LAST_LAUNCH_OFFSET_FROM_TRACK_SIDE,
    });
  } else {
    lastLaunchText.text = "";
  }
}

/** Right of the slab, on the side away from the track. */
function placeLastLaunch(lastLaunchText: Text, { siloRect, flowsUp }: { siloRect: Rect; flowsUp: boolean }): void {
  const lastLaunchX: number = siloRect.w * TILE + LAST_LAUNCH_GAP_BESIDE_SLAB;
  if (flowsUp) {
    lastLaunchText.anchor.set(0, 0);
    lastLaunchText.position.set(lastLaunchX, LAST_LAUNCH_OFFSET_FROM_TRACK_SIDE);
  } else {
    lastLaunchText.anchor.set(0, 1);
    lastLaunchText.position.set(lastLaunchX, siloRect.h * TILE - LAST_LAUNCH_OFFSET_FROM_TRACK_SIDE);
  }
}
