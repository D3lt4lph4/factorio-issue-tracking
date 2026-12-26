// Keeps a name of one line inside the room it has: a name too wide for it is written smaller and, once it could no longer be read, cut short.
import type { Text } from "pixi.js";
import { cutToWidth } from "./cutToWidth";
import { shrinkToWidth } from "./shrinkToWidth";

/** A name is written no smaller than this share of its full size. */
export const SMALLEST_SHARE_OF_SIZE: number = 0.6;

/** Writes `name` in `nameText`; `fullScale` is the scale of a name that fits. */
export function fitName({ nameText, name, roomWidth, fullScale = 1 }: { nameText: Text; name: string; roomWidth: number; fullScale?: number }): void {
  nameText.text = cutToWidth({ measuringText: nameText, name, widestWidth: roomWidth / (fullScale * SMALLEST_SHARE_OF_SIZE) });
  shrinkToWidth(nameText, roomWidth, fullScale);
}
