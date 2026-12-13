// A work item: a small crate coloured by how long it has been in its step, with a mark when it carries warnings. It can be dimmed and highlighted.
import { Container, Graphics } from "pixi.js";
import { ITEM_SIZE } from "../layout/floorMeasures";
import type { ItemLayout } from "../layout/floorLayout";
import { itemColour, selectionColour, TILE, toneColour } from "./floorPalette";

const DIMMED_ALPHA = 0.18;

export class Item extends Container {
  private readonly ring: Graphics;

  constructor(readonly layout: ItemLayout) {
    super();
    const size = ITEM_SIZE * TILE;
    const half = size / 2;
    this.position.set(layout.centre.x * TILE, layout.centre.y * TILE);

    const crate = new Graphics();
    crate.roundRect(-half + 1.5, -half + 2, size, size, 3).fill({ color: 0x000000, alpha: 0.45 });
    crate.roundRect(-half, -half, size, size, 3).fill(toneColour[layout.item.tone]).stroke({ width: 1.5, color: itemColour.edge });
    crate.rect(-half + 3, -1, size - 6, 2).fill({ color: 0x000000, alpha: 0.18 });
    this.addChild(crate);

    if (layout.item.warnings.length > 0) {
      const mark = new Graphics();
      const x = half - 1;
      const y = -half + 1;
      mark.poly([x, y - 5, x + 5, y + 4, x - 5, y + 4]).fill(itemColour.warning).stroke({ width: 1, color: itemColour.warningEdge });
      this.addChild(mark);
    }

    this.ring = new Graphics().roundRect(-half - 4, -half - 4, size + 8, size + 8, 5).stroke({ width: 2.5, color: selectionColour });
    this.ring.visible = false;
    this.addChild(this.ring);
  }

  setDimmed(dimmed: boolean): void {
    this.alpha = dimmed ? DIMMED_ALPHA : 1;
  }

  setHighlighted(highlighted: boolean): void {
    this.ring.visible = highlighted;
  }
}
