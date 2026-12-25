// A work item: a small bevelled crate coloured by how long it has been in its step, with a warning mark when it carries warnings.
// Drawn from textures made once per scene, so hundreds of items stay cheap; it can be dimmed, highlighted, and reused for another item after a reload.
import { Container, Graphics, Rectangle, type Renderer, Sprite, type Texture } from "pixi.js";
import type { AgeTone } from "../../api/generated/AgeTone";
import { ITEM_SIZE } from "../layout/floorMeasures";
import type { ItemLayout } from "../layout/line/lineLayout";
import { itemColour, selectionColour, TILE, toneColour } from "./floorPalette";
import { mixedColour } from "./mixedColour";

const DIMMED_ALPHA = 0.18;
const SIZE = ITEM_SIZE * TILE;
const PADDING = 5;

export interface ItemTextures {
  crate: Record<AgeTone, Texture>;
  warning: Texture;
  ring: Texture;
}

function render(renderer: Renderer, g: Graphics, size: number): Texture {
  const texture = renderer.generateTexture({ target: g, frame: new Rectangle(-size / 2, -size / 2, size, size), resolution: 4 });
  g.destroy();
  return texture;
}

export function createItemTextures(renderer: Renderer): ItemTextures {
  const halfSize = SIZE / 2;
  const crate = (ageTone: AgeTone): Texture => {
    const colour = toneColour[ageTone];
    const g = new Graphics();
    g.roundRect(-halfSize + 1.2, -halfSize + 2, SIZE, SIZE, 3).fill({ color: 0x000000, alpha: 0.5 });
    g.roundRect(-halfSize, -halfSize, SIZE, SIZE, 3).fill(itemColour.edge);
    g.roundRect(-halfSize + 1.3, -halfSize + 1.3, SIZE - 2.6, SIZE - 2.6, 2).fill(colour);
    // Bevel: lit top and left, shaded bottom and right.
    g.rect(-halfSize + 1.3, -halfSize + 1.3, SIZE - 2.6, 1.6).fill(mixedColour(colour, { towards: 0xffffff, share: 0.45 }));
    g.rect(-halfSize + 1.3, -halfSize + 1.3, 1.6, SIZE - 2.6).fill(mixedColour(colour, { towards: 0xffffff, share: 0.3 }));
    g.rect(-halfSize + 1.3, halfSize - 2.9, SIZE - 2.6, 1.6).fill(mixedColour(colour, { towards: 0x000000, share: 0.35 }));
    g.rect(halfSize - 2.9, -halfSize + 1.3, 1.6, SIZE - 2.6).fill(mixedColour(colour, { towards: 0x000000, share: 0.25 }));
    // Lid seam and corner nails.
    g.rect(-halfSize + 3, -0.6, SIZE - 6, 1.2).fill(mixedColour(colour, { towards: 0x000000, share: 0.4 }));
    for (const [x, y] of [
      [-halfSize + 3.4, -halfSize + 3.4],
      [halfSize - 3.4, -halfSize + 3.4],
      [-halfSize + 3.4, halfSize - 3.4],
      [halfSize - 3.4, halfSize - 3.4],
    ] as const) {
      g.circle(x, y, 0.8).fill(mixedColour(colour, { towards: 0x000000, share: 0.5 }));
    }
    return render(renderer, g, SIZE + 2 * PADDING);
  };

  const warning = new Graphics();
  warning.poly([0, -5.5, 5.5, 4.2, -5.5, 4.2]).fill(itemColour.warning).stroke({ width: 1.2, color: itemColour.warningEdge, join: "round" });
  warning.rect(-0.7, -2.4, 1.4, 3.6).fill(itemColour.warningEdge);
  warning.rect(-0.7, 2, 1.4, 1.3).fill(itemColour.warningEdge);

  const ring = new Graphics().roundRect(-halfSize - 4, -halfSize - 4, SIZE + 8, SIZE + 8, 5).stroke({ width: 2.5, color: selectionColour });

  return {
    crate: { within: crate("within"), up_to_twice: crate("up_to_twice"), beyond: crate("beyond") },
    warning: render(renderer, warning, 14),
    ring: render(renderer, ring, SIZE + 14),
  };
}

export function destroyItemTextures(itemTextures: ItemTextures): void {
  for (const texture of [...Object.values(itemTextures.crate), itemTextures.warning, itemTextures.ring]) {
    texture.destroy(true);
  }
}

export class Item extends Container {
  private readonly crate: Sprite;
  private readonly warning: Sprite;
  private readonly ring: Sprite;
  itemLayout!: ItemLayout;

  constructor(itemLayout: ItemLayout, private readonly itemTextures: ItemTextures) {
    super();
    this.crate = new Sprite({ texture: itemTextures.crate.within, anchor: 0.5 });
    this.warning = new Sprite({ texture: itemTextures.warning, anchor: 0.5 });
    this.warning.position.set(SIZE / 2 - 1, -SIZE / 2 + 1);
    this.ring = new Sprite({ texture: itemTextures.ring, anchor: 0.5 });
    this.ring.visible = false;
    this.addChild(this.crate, this.warning, this.ring);
    this.update(itemLayout);
  }

  /** Takes on the work item and its spot; does not move the crate (the scene places or sends it). */
  update(itemLayout: ItemLayout): void {
    this.itemLayout = itemLayout;
    this.crate.texture = this.itemTextures.crate[itemLayout.item.age_tone];
    this.warning.visible = itemLayout.item.item_warnings.length > 0;
    this.scale.set(1);
    this.visible = true;
  }

  /** Puts the crate on its spot. */
  place(): void {
    this.position.set(this.itemLayout.centre.x * TILE, this.itemLayout.centre.y * TILE);
  }

  setDimmed(dimmed: boolean): void {
    this.alpha = dimmed ? DIMMED_ALPHA : 1;
  }

  setHighlighted(highlighted: boolean): void {
    this.ring.visible = highlighted;
  }
}
