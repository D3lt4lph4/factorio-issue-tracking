// The shadow cast on the floor by what stands on it, light falling from the top left. The taller the thing, the further its
// shadow reaches: a low thing has offsets of its own, the tall ones share these.
import type { Graphics } from "pixi.js";
import { shadowColour } from "./floorPalette";

/** The same whatever the height of the thing. */
export const FLOOR_SHADOW_OPACITY: number = 0.45;

export const TALL_SHADOW_OFFSET_X: number = 5;
export const TALL_SHADOW_OFFSET_Y: number = 7;

/** The shadow of a tall thing whose outline is a box with rounded corners, its top left corner at 0, 0. */
export function castTallShadow(g: Graphics, { width, height, cornerRadius }: { width: number; height: number; cornerRadius: number }): void {
  g.roundRect(TALL_SHADOW_OFFSET_X, TALL_SHADOW_OFFSET_Y, width, height, cornerRadius).fill({ color: shadowColour, alpha: FLOOR_SHADOW_OPACITY });
}
