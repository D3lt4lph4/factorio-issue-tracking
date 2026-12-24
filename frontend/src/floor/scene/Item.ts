// A work item: a small bevelled crate coloured by how long it has been in its step, with a warning mark when it carries warnings.
// Drawn from textures made once per scene, so hundreds of items stay cheap; it can be dimmed, highlighted, and reused for another item after a reload.
import { Container, Graphics, Rectangle, type Renderer, Sprite, type Texture } from "pixi.js";
import type { AgeTone } from "../../api/generated/AgeTone";
import { ITEM_SIZE } from "../layout/floorMeasures";
import type { ItemLayout } from "../layout/line/lineLayout";
import { itemColour, selectionColour, TILE, toneColour } from "./floorPalette";

const DIMMED_ALPHA = 0.18;
const SIZE = ITEM_SIZE * TILE;
const PAD = 5;

export interface ItemTextures {
  crate: Record<AgeTone, Texture>;
  warning: Texture;
  ring: Texture;
}

function mix(a: number, b: number, t: number): number {
  const channel = (shift: number) => Math.round(((a >> shift) & 255) * (1 - t) + ((b >> shift) & 255) * t);
  return (channel(16) << 16) | (channel(8) << 8) | channel(0);
}

function render(renderer: Renderer, g: Graphics, size: number): Texture {
  const texture = renderer.generateTexture({ target: g, frame: new Rectangle(-size / 2, -size / 2, size, size), resolution: 4 });
  g.destroy();
  return texture;
}

export function createItemTextures(renderer: Renderer): ItemTextures {
  const half = SIZE / 2;
  const crate = (tone: AgeTone): Texture => {
    const colour = toneColour[tone];
    const g = new Graphics();
    g.roundRect(-half + 1.2, -half + 2, SIZE, SIZE, 3).fill({ color: 0x000000, alpha: 0.5 });
    g.roundRect(-half, -half, SIZE, SIZE, 3).fill(itemColour.edge);
    g.roundRect(-half + 1.3, -half + 1.3, SIZE - 2.6, SIZE - 2.6, 2).fill(colour);
    // Bevel: lit top and left, shaded bottom and right.
    g.rect(-half + 1.3, -half + 1.3, SIZE - 2.6, 1.6).fill(mix(colour, 0xffffff, 0.45));
    g.rect(-half + 1.3, -half + 1.3, 1.6, SIZE - 2.6).fill(mix(colour, 0xffffff, 0.3));
    g.rect(-half + 1.3, half - 2.9, SIZE - 2.6, 1.6).fill(mix(colour, 0x000000, 0.35));
    g.rect(half - 2.9, -half + 1.3, 1.6, SIZE - 2.6).fill(mix(colour, 0x000000, 0.25));
    // Lid seam and corner nails.
    g.rect(-half + 3, -0.6, SIZE - 6, 1.2).fill(mix(colour, 0x000000, 0.4));
    for (const [x, y] of [
      [-half + 3.4, -half + 3.4],
      [half - 3.4, -half + 3.4],
      [-half + 3.4, half - 3.4],
      [half - 3.4, half - 3.4],
    ] as const) {
      g.circle(x, y, 0.8).fill(mix(colour, 0x000000, 0.5));
    }
    return render(renderer, g, SIZE + 2 * PAD);
  };

  const warning = new Graphics();
  warning.poly([0, -5.5, 5.5, 4.2, -5.5, 4.2]).fill(itemColour.warning).stroke({ width: 1.2, color: itemColour.warningEdge, join: "round" });
  warning.rect(-0.7, -2.4, 1.4, 3.6).fill(itemColour.warningEdge);
  warning.rect(-0.7, 2, 1.4, 1.3).fill(itemColour.warningEdge);

  const ring = new Graphics().roundRect(-half - 4, -half - 4, SIZE + 8, SIZE + 8, 5).stroke({ width: 2.5, color: selectionColour });

  return {
    crate: { within: crate("within"), up_to_twice: crate("up_to_twice"), beyond: crate("beyond") },
    warning: render(renderer, warning, 14),
    ring: render(renderer, ring, SIZE + 14),
  };
}

export function destroyItemTextures(textures: ItemTextures): void {
  for (const texture of [...Object.values(textures.crate), textures.warning, textures.ring]) {
    texture.destroy(true);
  }
}

export class Item extends Container {
  private readonly crate: Sprite;
  private readonly warning: Sprite;
  private readonly ring: Sprite;
  layout!: ItemLayout;

  constructor(layout: ItemLayout, private readonly textures: ItemTextures) {
    super();
    this.crate = new Sprite({ texture: textures.crate.within, anchor: 0.5 });
    this.warning = new Sprite({ texture: textures.warning, anchor: 0.5 });
    this.warning.position.set(SIZE / 2 - 1, -SIZE / 2 + 1);
    this.ring = new Sprite({ texture: textures.ring, anchor: 0.5 });
    this.ring.visible = false;
    this.addChild(this.crate, this.warning, this.ring);
    this.update(layout);
  }

  /** Takes on the work item and its spot; does not move the crate (the scene places or sends it). */
  update(layout: ItemLayout): void {
    this.layout = layout;
    this.crate.texture = this.textures.crate[layout.item.age_tone];
    this.warning.visible = layout.item.item_warnings.length > 0;
    this.scale.set(1);
    this.visible = true;
  }

  /** Puts the crate on its spot. */
  place(): void {
    this.position.set(this.layout.centre.x * TILE, this.layout.centre.y * TILE);
  }

  setDimmed(dimmed: boolean): void {
    this.alpha = dimmed ? DIMMED_ALPHA : 1;
  }

  setHighlighted(highlighted: boolean): void {
    this.ring.visible = highlighted;
  }
}
