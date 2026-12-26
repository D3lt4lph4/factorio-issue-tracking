// The work items that fell off a line, lying on the ground below its first belt: a stain with a few scattered items and their count.
import { Container, Graphics, type Text } from "pixi.js";
import type { SpillLayout } from "../layout/line/lineLayout";
import { countBesideLineText, OF_TOTAL_BESIDE_LINE_OFFSET_Y, ofTotalBesideLineText } from "./countBesideLine";
import { spillColour, TILE } from "./floorPalette";
import { CLOSE_OUTLINE_GAPS, outlineBox } from "./outlines";

const STAIN_OPACITY: number = 0.55;
/** A second stain over the left of the first, where the items lie: its centre and radii are shares of the patch's width and height. */
const INNER_STAIN: Record<"centreXShare" | "centreYShare" | "radiusXShare" | "radiusYShare" | "opacity", number> = { centreXShare: 0.3, centreYShare: 0.5, radiusXShare: 0.3, radiusYShare: 0.42, opacity: 0.5 };

/** Where the scattered items lie, as shares of the patch, each with its turn in radians. At most this many are drawn. */
const SCATTER: [xShare: number, yShare: number, turnAngle: number][] = [
  [0.14, 0.3, 0.3],
  [0.3, 0.68, -0.5],
  [0.44, 0.34, 0.9],
  [0.2, 0.52, 1.3],
  [0.38, 0.52, -0.2],
];
const WORK_ITEM_SIZE: number = 9;
const WORK_ITEM_EDGE_THICKNESS: number = 1;

const COUNT_POSITION_SHARE: number = 0.74;

const OUTLINE_CORNER_RADIUS: number = 12;

function drawStain(g: Graphics, { width, height }: { width: number; height: number }): void {
  g.ellipse(width / 2, height / 2, width / 2, height / 2).fill({ color: spillColour.stain, alpha: STAIN_OPACITY });
  g.ellipse(
    width * INNER_STAIN.centreXShare,
    height * INNER_STAIN.centreYShare,
    width * INNER_STAIN.radiusXShare,
    height * INNER_STAIN.radiusYShare,
  ).fill({ color: spillColour.stain, alpha: INNER_STAIN.opacity });
}

/** The first spilled items, lying turned on the stain. */
function drawSpilledWorkItems(g: Graphics, { width, height, workItemCount }: { width: number; height: number; workItemCount: number }): void {
  for (const [x, y, turnAngle] of SCATTER.slice(0, workItemCount)) {
    const cx: number = x * width;
    const cy: number = y * height;
    const cos: number = Math.cos(turnAngle) * (WORK_ITEM_SIZE / 2);
    const sin: number = Math.sin(turnAngle) * (WORK_ITEM_SIZE / 2);
    g.poly([cx - cos + sin, cy - sin - cos, cx + cos + sin, cy + sin - cos, cx + cos - sin, cy + sin + cos, cx - cos - sin, cy - sin + cos])
      .fill(spillColour.workItem)
      .stroke({ width: WORK_ITEM_EDGE_THICKNESS, color: spillColour.workItemEdge });
  }
}

export class Spill extends Container {
  private readonly ground: Graphics = new Graphics();
  private readonly countText: Text;
  private readonly ofText: Text;
  private matchedWorkItemCount: number | null = null;
  private readonly outline: Graphics = new Graphics();
  private readonly hoverOutline: Graphics = new Graphics();
  layout!: SpillLayout;

  constructor(spillLayout: SpillLayout) {
    super();
    this.countText = countBesideLineText();
    this.ofText = ofTotalBesideLineText();
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.ground, this.countText, this.ofText, this.hoverOutline, this.outline);
    this.update(spillLayout);
  }

  update(spillLayout: SpillLayout): void {
    this.layout = spillLayout;
    const { rect, workItems }: SpillLayout = spillLayout;
    const width: number = rect.w * TILE;
    const height: number = rect.h * TILE;
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g: Graphics = this.ground.clear();
    drawStain(g, { width, height });
    drawSpilledWorkItems(g, { width, height, workItemCount: workItems.length });
    this.countText.position.set(width * COUNT_POSITION_SHARE, height / 2);
    this.writeCount();

    outlineBox({ selectionOutline: this.outline, hoverOutline: this.hoverOutline }, { width, height, cornerRadius: OUTLINE_CORNER_RADIUS, outlineGaps: CLOSE_OUTLINE_GAPS });
  }

  /** How many of the items match the active filters; null when no filter is on, and the count is the total. */
  setMatchedWorkItemCount(matchedWorkItemCount: number | null): void {
    this.matchedWorkItemCount = matchedWorkItemCount;
    this.writeCount();
  }

  private writeCount(): void {
    const totalWorkItemCount: number = this.layout.workItems.length;
    this.countText.text = String(this.matchedWorkItemCount ?? totalWorkItemCount);
    this.ofText.text = this.matchedWorkItemCount === null ? "" : `of ${totalWorkItemCount}`;
    this.ofText.position.set(this.countText.x, this.countText.y + OF_TOTAL_BESIDE_LINE_OFFSET_Y);
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }

  setHovered(hovered: boolean): void {
    this.hoverOutline.visible = hovered;
  }
}
