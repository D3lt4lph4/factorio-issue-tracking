// The name of a line, written on the floor above the start of its row.
import { Container } from "pixi.js";
import type { LineNameLayout } from "../layout/floorLayout";
import { floorText } from "./floorText";
import { textColour, TILE } from "./floorPalette";

export class LineName extends Container {
  constructor(readonly layout: LineNameLayout) {
    super();
    this.position.set(layout.at.x * TILE, layout.at.y * TILE);
    this.addChild(floorText(layout.text.toUpperCase(), { size: 15, colour: textColour.muted, weight: "700", letterSpacing: 1.2 }));
  }
}
