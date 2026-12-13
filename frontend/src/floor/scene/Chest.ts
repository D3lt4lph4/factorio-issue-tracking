// A chest collecting items that left a line: the large released chest at the end of a line that ends, or a small exit chest beside a line's last station with the exit's name.
import { Container, Graphics, type Text } from "pixi.js";
import { EXIT_SLOT } from "../layout/floorMeasures";
import type { ChestLayout } from "../layout/floorLayout";
import { floorText } from "./floorText";
import { chestColour, TILE, textColour } from "./floorPalette";

function capitalised(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export class Chest extends Container {
  private readonly countText: Text;

  constructor(readonly layout: ChestLayout) {
    super();
    const { rect, kind } = layout;
    const width = rect.w * TILE;
    const height = rect.h * TILE;
    const released = kind === "released";
    this.position.set(rect.x * TILE, rect.y * TILE);

    const crate = new Graphics();
    crate.roundRect(4, 5, width, height, 5).fill({ color: 0x000000, alpha: 0.4 });
    crate.roundRect(0, 0, width, height, 5).fill(released ? chestColour.releasedTrim : chestColour.strap);
    const inset = released ? 4 : 3;
    crate.roundRect(inset, inset, width - 2 * inset, height - 2 * inset, 3).fill(released ? chestColour.releasedBody : chestColour.body);
    // Lid seam and two straps.
    crate.rect(inset, height * 0.3, width - 2 * inset, 2).fill(chestColour.strap);
    for (const x of [width * 0.2, width * 0.8]) {
      crate.rect(x - 2, inset, 4, height - 2 * inset).fill({ color: chestColour.strap, alpha: 0.7 });
    }
    for (const [x, y] of [
      [inset + 4, inset + 4],
      [width - inset - 4, inset + 4],
      [inset + 4, height - inset - 4],
      [width - inset - 4, height - inset - 4],
    ] as const) {
      crate.circle(x, y, released ? 2.2 : 1.4).fill(chestColour.rivet);
    }
    this.addChild(crate);

    if (released) {
      const label = floorText(capitalised(layout.label), { size: 15, colour: textColour.strong, weight: "600" });
      label.anchor.set(0.5, 0);
      label.position.set(width / 2, height * 0.08);
      this.addChild(label);
      this.countText = floorText(String(layout.count), { size: 40, colour: textColour.strong, weight: "700" });
      this.countText.anchor.set(0.5);
      this.countText.position.set(width / 2, height * 0.64);
    } else {
      this.countText = floorText(String(layout.count), { size: 16, colour: textColour.strong, weight: "700" });
      this.countText.anchor.set(0.5);
      this.countText.position.set(width / 2, height * 0.6);
      const name = floorText(layout.label, {
        size: 12,
        colour: textColour.muted,
        wrapWidth: (EXIT_SLOT - 0.4) * TILE,
      });
      name.position.set(0, height + 4);
      this.addChild(name);
    }
    this.addChild(this.countText);
  }

  setCount(count: number): void {
    this.countText.text = String(count);
  }
}
