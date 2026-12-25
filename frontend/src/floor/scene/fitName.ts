// Keeps a name of one line inside the room it has: a name too wide for it is written smaller and, once it could no longer be read, cut short.
import type { Text } from "pixi.js";
import { shrinkToWidth } from "./shrinkToWidth";

/** A name is written no smaller than this share of its full size. */
const SMALLEST_SHARE_OF_SIZE = 0.6;

/** Writes `name` in `nameText`; `fullScale` is the scale of a name that fits. */
export function fitName({ nameText, name, roomWidth, fullScale = 1 }: { nameText: Text; name: string; roomWidth: number; fullScale?: number }): void {
  nameText.text = name;
  const widestUnscaledWidth = roomWidth / (fullScale * SMALLEST_SHARE_OF_SIZE);
  const unscaledWidth = nameText.getLocalBounds().width;
  if (unscaledWidth > widestUnscaledWidth) {
    let keptLetterCount = Math.floor((name.length * widestUnscaledWidth) / unscaledWidth);
    nameText.text = cutShort(name, keptLetterCount);
    // The letters kept may be wider than the average one.
    while (keptLetterCount > 1 && nameText.getLocalBounds().width > widestUnscaledWidth) {
      keptLetterCount -= 1;
      nameText.text = cutShort(name, keptLetterCount);
    }
  }
  shrinkToWidth(nameText, roomWidth, fullScale);
}

function cutShort(name: string, keptLetterCount: number): string {
  return `${name.slice(0, keptLetterCount).trimEnd()}…`;
}
