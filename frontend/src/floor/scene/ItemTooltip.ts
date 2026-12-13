// The small card shown beside the pointer when it rests on a work item (desktop): its reference, title and days in step of the expected.
// Drawn in screen space; redrawn only when the hovered item changes.
import { Container, Graphics, type Text } from "pixi.js";
import type { FloorItem } from "../../api/generated/FloorItem";
import { floorText } from "./floorText";
import { machineColour, textColour, toneColour } from "./floorPalette";

const PAD = 8;
const MAX_WIDTH = 260;

function days(value: number): string {
  return value >= 10 ? value.toFixed(0) : value.toFixed(1).replace(/\.0$/, "");
}

export class ItemTooltip extends Container {
  private readonly card = new Graphics();
  private readonly title: Text;
  private readonly detail: Text;
  private shown: FloorItem | null = null;

  constructor() {
    super();
    this.title = floorText("", { size: 13, colour: textColour.strong, weight: "600", wrapWidth: MAX_WIDTH - 2 * PAD });
    this.detail = floorText("", { size: 12, colour: textColour.muted });
    this.title.resolution = window.devicePixelRatio || 1;
    this.detail.resolution = window.devicePixelRatio || 1;
    this.addChild(this.card, this.title, this.detail);
    this.visible = false;
    this.eventMode = "none";
  }

  /** `x`, `y` is the pointer on screen; the card stays inside a view of `viewWidth` × `viewHeight`. */
  show(item: FloorItem, x: number, y: number, viewWidth: number, viewHeight: number): void {
    if (this.shown !== item) {
      this.shown = item;
      this.title.text = `#${item.iid} ${item.title}`;
      this.detail.text = `${days(item.days_in_step)} of ${days(item.expected_days)} days in step`;
      this.title.position.set(PAD + 8, PAD);
      this.detail.position.set(PAD + 8, PAD + this.title.height + 3);
      const width = Math.min(MAX_WIDTH, Math.max(this.title.width, this.detail.width) + 2 * PAD + 8);
      const height = this.detail.y + this.detail.height + PAD;
      this.card
        .clear()
        .roundRect(0, 0, width, height, 6)
        .fill({ color: machineColour.edge, alpha: 0.96 })
        .stroke({ width: 1, color: machineColour.slotEdge })
        .roundRect(PAD - 2, PAD, 4, height - 2 * PAD, 2)
        .fill(toneColour[item.tone]);
    }
    const width = this.card.width;
    const height = this.card.height;
    const left = x + 14 + width > viewWidth ? x - 14 - width : x + 14;
    const top = Math.min(viewHeight - height - 4, Math.max(4, y + 14));
    this.position.set(Math.max(4, left), top);
    this.visible = true;
  }

  hide(): void {
    this.visible = false;
    this.shown = null;
  }
}
