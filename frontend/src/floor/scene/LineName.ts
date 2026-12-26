// The name of a line, written on the floor above the start of its row: small on the detailed floor, large on the simplified one, never wider than its row or its column.
import { Container, type Text } from "pixi.js";
import type { LineNameLayout } from "../layout/line/lineLayout";
import { fitName } from "./fitName";
import { floorText } from "./floorText";
import { textColour, TILE } from "./floorPalette";

/** A name written larger than this is a large one: brighter, and raised. In world pixels. */
const LARGEST_SMALL_NAME_SIZE: number = 20;
/** In tiles. */
const LARGE_NAME_RAISED_HEIGHT: number = 0.25;
/** The space between two letters is the size of the text divided by this. */
const TEXT_SIZE_PER_LETTER_SPACING: number = 12;

export class LineName extends Container {
  private readonly text: Text;

  /** `size` in world pixels; `maxWidth` in tiles. */
  constructor(lineNameLayout: LineNameLayout, private readonly size: number, maxWidth: number) {
    super();
    this.text = floorText({
      size,
      colour: size > LARGEST_SMALL_NAME_SIZE ? textColour.strong : textColour.muted,
      weight: "700",
      letterSpacing: size / TEXT_SIZE_PER_LETTER_SPACING,
    });
    this.addChild(this.text);
    this.update(lineNameLayout, maxWidth);
  }

  update(lineNameLayout: LineNameLayout, maxWidth: number): void {
    this.position.set(lineNameLayout.at.x * TILE, lineNameLayout.at.y * TILE - (this.size > LARGEST_SMALL_NAME_SIZE ? LARGE_NAME_RAISED_HEIGHT * TILE : 0));
    fitName({ nameText: this.text, name: lineNameLayout.text.toUpperCase(), roomWidth: maxWidth * TILE });
  }
}
