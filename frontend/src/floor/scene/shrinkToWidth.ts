// Keeps a text of one line inside the room it has: a text too wide for it is written smaller.
import type { Text } from "pixi.js";

/** `fullScale` is the scale of a text that fits. */
export function shrinkToWidth(text: Text, roomWidth: number, fullScale: number = 1): void {
  const unscaledWidth: number = text.getLocalBounds().width;
  if (unscaledWidth * fullScale > roomWidth) {
    text.scale.set(roomWidth / unscaledWidth);
  } else {
    text.scale.set(fullScale);
  }
}
