// The work items that fell off a line, lying on the ground below its first belt: a stain with a few scattered items and their count.
import { Container, Graphics, type Text } from "pixi.js";
import type { SpillLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { hoverColour, selectionColour, spillColour, textColour, TILE } from "./floorPalette";

/** Where the scattered items lie, as shares of the patch, each with its turn in radians. At most this many are drawn. */
const SCATTER = [
  [0.14, 0.3, 0.3],
  [0.3, 0.68, -0.5],
  [0.44, 0.34, 0.9],
  [0.2, 0.52, 1.3],
  [0.38, 0.52, -0.2],
] as const;
const ITEM_SIZE = 9;

export class Spill extends Container {
  private readonly ground = new Graphics();
  private readonly countText: Text;
  private readonly ofText: Text;
  private matchedCount: number | null = null;
  private readonly outline = new Graphics();
  private readonly hoverOutline = new Graphics();
  layout!: SpillLayout;

  constructor(spillLayout: SpillLayout) {
    super();
    this.countText = floorText({ size: 20, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(0.5);
    this.ofText = floorText({ size: 10, colour: textColour.strong, weight: "600" });
    this.ofText.anchor.set(0.5, 0);
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.ground, this.countText, this.ofText, this.hoverOutline, this.outline);
    this.update(spillLayout);
  }

  update(spillLayout: SpillLayout): void {
    this.layout = spillLayout;
    const { rect, items } = spillLayout;
    const width = rect.w * TILE;
    const height = rect.h * TILE;
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g = this.ground.clear();
    g.ellipse(width / 2, height / 2, width / 2, height / 2).fill({ color: spillColour.stain, alpha: 0.55 });
    g.ellipse(width * 0.3, height * 0.5, width * 0.3, height * 0.42).fill({ color: spillColour.stain, alpha: 0.5 });
    for (const [x, y, turnAngle] of SCATTER.slice(0, items.length)) {
      const cx = x * width;
      const cy = y * height;
      const cos = Math.cos(turnAngle) * (ITEM_SIZE / 2);
      const sin = Math.sin(turnAngle) * (ITEM_SIZE / 2);
      g.poly([cx - cos + sin, cy - sin - cos, cx + cos + sin, cy + sin - cos, cx + cos - sin, cy + sin + cos, cx - cos - sin, cy - sin + cos])
        .fill(spillColour.item)
        .stroke({ width: 1, color: spillColour.itemEdge });
    }
    this.countText.position.set(width * 0.74, height / 2);
    this.writeCount();

    this.outline.clear().roundRect(-5, -5, width + 10, height + 10, 12).stroke({ width: 3, color: selectionColour });
    this.hoverOutline.clear().roundRect(-4, -4, width + 8, height + 8, 12).stroke({ width: 2, color: hoverColour, alpha: 0.75 });
  }

  /** How many of the items match the active filters; null when no filter is on, and the count is the total. */
  setMatched(matchedCount: number | null): void {
    this.matchedCount = matchedCount;
    this.writeCount();
  }

  private writeCount(): void {
    const total = this.layout.items.length;
    this.countText.text = String(this.matchedCount ?? total);
    this.ofText.text = this.matchedCount === null ? "" : `of ${total}`;
    this.ofText.position.set(this.countText.x, this.countText.y + 9);
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }

  setHovered(hovered: boolean): void {
    this.hoverOutline.visible = hovered;
  }
}
