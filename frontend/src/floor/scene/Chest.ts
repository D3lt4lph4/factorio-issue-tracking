// A chest collecting items that left a line: the large released chest at the end of a line that ends, with its name and count,
// or a small exit chest beside a line's last station with its count and the exit's name below.
import { Container, Graphics, type Text } from "pixi.js";
import { EXIT_SLOT } from "../layout/floorMeasures";
import type { ChestLayout } from "../layout/floorLayout";
import { floorText } from "./floorText";
import { chestColour, TILE, textColour } from "./floorPalette";

function capitalised(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export class Chest extends Container {
  private readonly crate = new Graphics();
  private readonly labelText: Text;
  private readonly countText: Text;
  private readonly released: boolean;
  layout!: ChestLayout;

  constructor(layout: ChestLayout) {
    super();
    this.released = layout.kind === "released";
    this.labelText = this.released
      ? floorText("", { size: 15, colour: textColour.strong, weight: "600" })
      : floorText("", { size: 12, colour: textColour.muted, wrapWidth: (EXIT_SLOT - 0.4) * TILE });
    this.countText = floorText("", { size: this.released ? 40 : 15, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(0.5);
    this.addChild(this.crate, this.labelText, this.countText);
    this.update(layout);
  }

  update(layout: ChestLayout): void {
    this.layout = layout;
    const { rect } = layout;
    const width = rect.w * TILE;
    const height = rect.h * TILE;
    const released = this.released;
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g = this.crate.clear();
    const band = released ? chestColour.releasedTrim : chestColour.band;
    const inset = released ? 5 : 3;
    g.roundRect(4, 6, width, height, 5).fill({ color: 0x000000, alpha: 0.45 });
    g.roundRect(0, 0, width, height, 5).fill(band);
    g.roundRect(inset, inset, width - 2 * inset, height - 2 * inset, 3).fill(released ? chestColour.releasedBody : chestColour.body);
    // Planks, the lid's edge and the metal bands over them.
    const planks = released ? 6 : 3;
    for (let plank = 1; plank < planks; plank += 1) {
      const y = inset + ((height - 2 * inset) * plank) / planks;
      g.rect(inset, y - 0.6, width - 2 * inset, 1.2).fill(chestColour.seam);
    }
    g.rect(inset, height * 0.3, width - 2 * inset, released ? 3 : 2).fill(band);
    g.rect(inset, height * 0.3 + (released ? 3 : 2), width - 2 * inset, 1.5).fill({ color: 0x000000, alpha: 0.35 });
    for (const x of [width * 0.18, width * 0.82]) {
      g.rect(x - (released ? 3 : 2), inset, released ? 6 : 4, height - 2 * inset).fill({ color: band, alpha: 0.85 });
    }
    g.rect(inset, inset, width - 2 * inset, 1.5).fill({ color: 0xffffff, alpha: 0.12 });
    for (const [x, y] of [
      [inset + 4, inset + 4],
      [width - inset - 4, inset + 4],
      [inset + 4, height - inset - 4],
      [width - inset - 4, height - inset - 4],
    ] as const) {
      g.circle(x, y, released ? 2.2 : 1.4).fill(chestColour.rivet);
    }

    if (released) {
      // A plate behind the count, so it reads on the planks.
      g.roundRect(width * 0.2, height * 0.42, width * 0.6, height * 0.42, 6).fill({ color: 0x000000, alpha: 0.4 });
      this.labelText.text = capitalised(layout.label);
      this.labelText.anchor.set(0.5, 0);
      this.labelText.position.set(width / 2, height * 0.07);
      this.countText.position.set(width / 2, height * 0.63);
    } else {
      this.labelText.text = layout.label;
      this.labelText.position.set(0, height + 4);
      this.countText.position.set(width / 2, height * 0.62);
    }
    this.countText.text = String(layout.count);
  }

  setCount(count: number): void {
    this.countText.text = String(count);
  }
}
