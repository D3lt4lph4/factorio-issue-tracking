// A small exit chest beside a line's last station, collecting the items that left the line by that exit: its count, and the exit's name below.
import { Container, Graphics, type Text } from "pixi.js";
import { EXIT_SLOT } from "../layout/floorMeasures";
import type { ChestLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { chestColour, TILE, textColour } from "./floorPalette";

const INSET = 3;

export class Chest extends Container {
  private readonly crate = new Graphics();
  private readonly labelText: Text;
  private readonly countText: Text;
  layout!: ChestLayout;

  constructor(layout: ChestLayout) {
    super();
    this.labelText = floorText("", { size: 12, colour: textColour.muted, wrapWidth: (EXIT_SLOT - 0.4) * TILE });
    this.countText = floorText("", { size: 15, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(0.5);
    this.addChild(this.crate, this.labelText, this.countText);
    this.update(layout);
  }

  update(layout: ChestLayout): void {
    this.layout = layout;
    const { rect } = layout;
    const width = rect.w * TILE;
    const height = rect.h * TILE;
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g = this.crate.clear();
    g.roundRect(4, 6, width, height, 5).fill({ color: 0x000000, alpha: 0.45 });
    g.roundRect(0, 0, width, height, 5).fill(chestColour.band);
    g.roundRect(INSET, INSET, width - 2 * INSET, height - 2 * INSET, 3).fill(chestColour.body);
    // Planks, the lid's edge and the metal bands over them.
    for (let plank = 1; plank < 3; plank += 1) {
      const y = INSET + ((height - 2 * INSET) * plank) / 3;
      g.rect(INSET, y - 0.6, width - 2 * INSET, 1.2).fill(chestColour.seam);
    }
    g.rect(INSET, height * 0.3, width - 2 * INSET, 2).fill(chestColour.band);
    g.rect(INSET, height * 0.3 + 2, width - 2 * INSET, 1.5).fill({ color: 0x000000, alpha: 0.35 });
    for (const x of [width * 0.18, width * 0.82]) {
      g.rect(x - 2, INSET, 4, height - 2 * INSET).fill({ color: chestColour.band, alpha: 0.85 });
    }
    g.rect(INSET, INSET, width - 2 * INSET, 1.5).fill({ color: 0xffffff, alpha: 0.12 });
    for (const [x, y] of [
      [INSET + 4, INSET + 4],
      [width - INSET - 4, INSET + 4],
      [INSET + 4, height - INSET - 4],
      [width - INSET - 4, height - INSET - 4],
    ] as const) {
      g.circle(x, y, 1.4).fill(chestColour.rivet);
    }

    this.labelText.text = layout.label;
    this.labelText.position.set(0, height + 4);
    this.countText.position.set(width / 2, height * 0.62);
    this.countText.text = String(layout.count);
  }
}
