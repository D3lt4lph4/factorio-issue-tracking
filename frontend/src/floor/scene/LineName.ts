// The name of a line, written on the floor above the start of its row: small on the detailed floor, large on the simplified one, never wider than its row.
import { Container, type Text } from "pixi.js";
import type { LineNameLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { textColour, TILE } from "./floorPalette";

export class LineName extends Container {
  private readonly text: Text;
  layout!: LineNameLayout;

  /** `size` in world pixels; `maxWidth` in tiles. */
  constructor(layout: LineNameLayout, private readonly size: number, private readonly maxWidth: number) {
    super();
    this.text = floorText("", {
      size,
      colour: size > 20 ? textColour.strong : textColour.muted,
      weight: "700",
      letterSpacing: size / 12,
    });
    this.addChild(this.text);
    this.update(layout, maxWidth);
  }

  update(layout: LineNameLayout, maxWidth: number = this.maxWidth): void {
    this.layout = layout;
    this.position.set(layout.at.x * TILE, layout.at.y * TILE - (this.size > 20 ? 0.25 * TILE : 0));
    this.text.text = layout.text.toUpperCase();
    this.text.scale.set(1);
    const room = maxWidth * TILE;
    if (this.text.width > room) {
      this.text.scale.set(room / this.text.width);
    }
  }
}
