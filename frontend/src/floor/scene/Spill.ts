// The work items that fell off a line, lying on the ground below its first belt: a stain with a few scattered items and their count.
import { Container, Graphics, type Text } from "pixi.js";
import type { SpillLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { hoverColour, selectionColour, spillColour, textColour, TILE } from "./floorPalette";

const STAIN_OPACITY = 0.55;
/** A second stain over the left of the first, where the items lie: its centre and radii are shares of the patch's width and height. */
const INNER_STAIN = { centreXShare: 0.3, centreYShare: 0.5, radiusXShare: 0.3, radiusYShare: 0.42, opacity: 0.5 };

/** Where the scattered items lie, as shares of the patch, each with its turn in radians. At most this many are drawn. */
const SCATTER = [
  [0.14, 0.3, 0.3],
  [0.3, 0.68, -0.5],
  [0.44, 0.34, 0.9],
  [0.2, 0.52, 1.3],
  [0.38, 0.52, -0.2],
] as const;
const ITEM_SIZE = 9;
const ITEM_EDGE_THICKNESS = 1;

/** A text anchored here is centred on its position. */
const CENTRE_ANCHOR_SHARE = 0.5;
const COUNT_FONT_SIZE = 20;
const COUNT_POSITION_SHARE = 0.74;
const OF_TOTAL_FONT_SIZE = 10;
/** From the middle of the count to the top of the "of <total>" under it. */
const OF_TOTAL_OFFSET_Y = 9;

const SELECTION_OUTLINE = { gap: 5, cornerRadius: 12, thickness: 3 };
const HOVER_OUTLINE = { gap: 4, cornerRadius: 12, thickness: 2, opacity: 0.75 };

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
    this.countText = floorText({ size: COUNT_FONT_SIZE, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(CENTRE_ANCHOR_SHARE);
    this.ofText = floorText({ size: OF_TOTAL_FONT_SIZE, colour: textColour.strong, weight: "600" });
    this.ofText.anchor.set(CENTRE_ANCHOR_SHARE, 0);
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
    g.ellipse(width / 2, height / 2, width / 2, height / 2).fill({ color: spillColour.stain, alpha: STAIN_OPACITY });
    g.ellipse(
      width * INNER_STAIN.centreXShare,
      height * INNER_STAIN.centreYShare,
      width * INNER_STAIN.radiusXShare,
      height * INNER_STAIN.radiusYShare,
    ).fill({ color: spillColour.stain, alpha: INNER_STAIN.opacity });
    for (const [x, y, turnAngle] of SCATTER.slice(0, items.length)) {
      const cx = x * width;
      const cy = y * height;
      const cos = Math.cos(turnAngle) * (ITEM_SIZE / 2);
      const sin = Math.sin(turnAngle) * (ITEM_SIZE / 2);
      g.poly([cx - cos + sin, cy - sin - cos, cx + cos + sin, cy + sin - cos, cx + cos - sin, cy + sin + cos, cx - cos - sin, cy - sin + cos])
        .fill(spillColour.item)
        .stroke({ width: ITEM_EDGE_THICKNESS, color: spillColour.itemEdge });
    }
    this.countText.position.set(width * COUNT_POSITION_SHARE, height / 2);
    this.writeCount();

    this.outline
      .clear()
      .roundRect(
        -SELECTION_OUTLINE.gap,
        -SELECTION_OUTLINE.gap,
        width + 2 * SELECTION_OUTLINE.gap,
        height + 2 * SELECTION_OUTLINE.gap,
        SELECTION_OUTLINE.cornerRadius,
      )
      .stroke({ width: SELECTION_OUTLINE.thickness, color: selectionColour });
    this.hoverOutline
      .clear()
      .roundRect(-HOVER_OUTLINE.gap, -HOVER_OUTLINE.gap, width + 2 * HOVER_OUTLINE.gap, height + 2 * HOVER_OUTLINE.gap, HOVER_OUTLINE.cornerRadius)
      .stroke({ width: HOVER_OUTLINE.thickness, color: hoverColour, alpha: HOVER_OUTLINE.opacity });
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
    this.ofText.position.set(this.countText.x, this.countText.y + OF_TOTAL_OFFSET_Y);
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }

  setHovered(hovered: boolean): void {
    this.hoverOutline.visible = hovered;
  }
}
