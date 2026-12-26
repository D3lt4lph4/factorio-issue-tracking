// Cuts a name too wide for its room short with "…".
import type { Text } from "pixi.js";

/** `name` followed by `keptEnd`, which is never cut, as wide as `widestWidth` at most. `measuringText` is left with what is returned written in it. */
export function cutToWidth({ measuringText, name, keptEnd = "", widestWidth }: { measuringText: Text; name: string; keptEnd?: string; widestWidth: number }): string {
  const wholeName: string = name + keptEnd;
  measuringText.text = wholeName;
  const wholeWidth: number = measuringText.getLocalBounds().width;
  if (wholeWidth <= widestWidth) {
    return wholeName;
  }
  let keptLetterCount: number = Math.min(name.length, Math.floor((wholeName.length * widestWidth) / wholeWidth));
  measuringText.text = cutShort(name, keptLetterCount) + keptEnd;
  // The letters kept may be wider than the average one.
  while (keptLetterCount > 1 && measuringText.getLocalBounds().width > widestWidth) {
    keptLetterCount -= 1;
    measuringText.text = cutShort(name, keptLetterCount) + keptEnd;
  }
  return measuringText.text;
}

function cutShort(name: string, keptLetterCount: number): string {
  return `${name.slice(0, keptLetterCount).trimEnd()}…`;
}
