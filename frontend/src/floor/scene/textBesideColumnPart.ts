// A text of a few short lines written right of a part of a column: the warning beside a machine, the last launch or departure beside a silo or platform.
import type { Text } from "pixi.js";
import { cutToWidth } from "./cutToWidth";
import { SMALLEST_SHARE_OF_SIZE } from "./fitName";

/** Beyond it are the frame of the group, the wall or the next column. */
const WIDTH_BESIDE_COLUMN_PART: number = 64;

/**
 * Writes `words` in `text`, with a line break only between two of them; `keptEnd` stays on the line of the last one. When a word is wider than
 * the room, or the lines higher, everything is written smaller; a word that could then hardly be read is cut short.
 */
export function writeBesideColumnPart({ text, words, keptEnd = "", roomHeight }: { text: Text; words: string; keptEnd?: string; roomHeight: number }): void {
  text.style.wordWrap = false;
  text.scale.set(1);
  const widestWidth: number = WIDTH_BESIDE_COLUMN_PART / SMALLEST_SHARE_OF_SIZE;
  const separateWords: string[] = words.split(" ");
  let widestWordWidth: number = 0;
  const fittedWords: string[] = separateWords.map((word: string, index: number): string => {
    const isLastWord: boolean = index === separateWords.length - 1;
    const fittedWord: string = cutToWidth({ measuringText: text, name: word, keptEnd: isLastWord ? keptEnd : "", widestWidth });
    widestWordWidth = Math.max(widestWordWidth, text.getLocalBounds().width);
    return fittedWord;
  });

  const wrapWidth: number = Math.max(WIDTH_BESIDE_COLUMN_PART, widestWordWidth);
  text.text = fittedWords.join(" ");
  text.style.wordWrap = true;
  text.style.wordWrapWidth = wrapWidth;
  text.scale.set(Math.min(WIDTH_BESIDE_COLUMN_PART / wrapWidth, roomHeight / text.getLocalBounds().height));
}
