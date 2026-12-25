// The small card shown beside the pointer when it rests on a work item (desktop): its reference, title and days in step of the expected.
// Drawn in screen space; redrawn only when the hovered item changes.
import { Container, Graphics, type Text } from "pixi.js";
import type { FloorItem } from "../../api/generated/FloorItem";
import type { Point, Size } from "../layout/geometry";
import { floorText } from "./floorText";
import { machineColour, textColour, toneColour } from "./floorPalette";

const PADDING = 8;
const MAX_WIDTH = 260;

function days(dayCount: number): string {
  return dayCount >= 10 ? dayCount.toFixed(0) : dayCount.toFixed(1).replace(/\.0$/, "");
}

export class ItemTooltip extends Container {
  private readonly card = new Graphics();
  private readonly title: Text;
  private readonly detail: Text;
  private shownFloorItem: FloorItem | null = null;

  constructor() {
    super();
    this.title = floorText({ size: 13, colour: textColour.strong, weight: "600", wrapWidth: MAX_WIDTH - 2 * PADDING });
    this.detail = floorText({ size: 12, colour: textColour.muted });
    this.title.resolution = window.devicePixelRatio || 1;
    this.detail.resolution = window.devicePixelRatio || 1;
    this.addChild(this.card, this.title, this.detail);
    this.visible = false;
    this.eventMode = "none";
  }

  /** `pointerPoint` is on screen; the card stays inside a view of `viewSize`. */
  show(floorItem: FloorItem, pointerPoint: Point, viewSize: Size): void {
    if (this.shownFloorItem !== floorItem) {
      this.shownFloorItem = floorItem;
      this.title.text = `#${floorItem.iid} ${floorItem.title}`;
      this.detail.text = `${days(floorItem.days_in_step)} of ${days(floorItem.expected_days)} days in step`;
      this.title.position.set(PADDING + 8, PADDING);
      this.detail.position.set(PADDING + 8, PADDING + this.title.height + 3);
      const width = Math.min(MAX_WIDTH, Math.max(this.title.width, this.detail.width) + 2 * PADDING + 8);
      const height = this.detail.y + this.detail.height + PADDING;
      this.card
        .clear()
        .roundRect(0, 0, width, height, 6)
        .fill({ color: machineColour.edge, alpha: 0.96 })
        .stroke({ width: 1, color: machineColour.slotEdge })
        .roundRect(PADDING - 2, PADDING, 4, height - 2 * PADDING, 2)
        .fill(toneColour[floorItem.age_tone]);
    }
    const width = this.card.width;
    const height = this.card.height;
    const left = pointerPoint.x + 14 + width > viewSize.width ? pointerPoint.x - 14 - width : pointerPoint.x + 14;
    const top = Math.min(viewSize.height - height - 4, Math.max(4, pointerPoint.y + 14));
    this.position.set(Math.max(4, left), top);
    this.visible = true;
  }

  hide(): void {
    this.visible = false;
    this.shownFloorItem = null;
  }
}
