// The small card shown beside the pointer when it rests on a work item (desktop): its reference, title and days in step of the expected.
// Drawn in screen space; redrawn only when the hovered item changes.
import { Container, Graphics, type Text } from "pixi.js";
import type { FloorWorkItem } from "../../api/generated/FloorWorkItem";
import type { Point, Size } from "../layout/geometry";
import { floorText } from "./floorText";
import { machineColour, textColour, toneColour } from "./floorPalette";

const PADDING: number = 8;
const MAX_WIDTH: number = 260;
/** Kept free on every side between the card and the edge of the view. */
const VIEW_MARGIN: number = 4;
/** From the pointer to the card, across and down. */
const GAP_BESIDE_POINTER: number = 14;

const CARD_CORNER_RADIUS: number = 6;
const CARD_OPACITY: number = 0.96;
const CARD_EDGE_THICKNESS: number = 1;

/** The stripe down the card's left side, in the colour of the item's age. */
const TONE_STRIPE_WIDTH: number = 4;
const TONE_STRIPE_CORNER_RADIUS: number = 2;
const TONE_STRIPE_REACH_INTO_PADDING: number = 2;
/** What the texts leave free at their left for the stripe. */
const TONE_STRIPE_ROOM_WIDTH: number = 8;

const TITLE_FONT_SIZE: number = 13;
const DETAIL_FONT_SIZE: number = 12;
const GAP_BELOW_TITLE: number = 3;

/** From this many days on, a count is written without its decimal. */
const MIN_DAY_COUNT_WRITTEN_WHOLE: number = 10;

function days(dayCount: number): string {
  return dayCount >= MIN_DAY_COUNT_WRITTEN_WHOLE ? dayCount.toFixed(0) : dayCount.toFixed(1).replace(/\.0$/, "");
}

export class WorkItemTooltip extends Container {
  private readonly card: Graphics = new Graphics();
  private readonly title: Text;
  private readonly detail: Text;
  private shownFloorWorkItem: FloorWorkItem | null = null;

  constructor() {
    super();
    this.title = floorText({ size: TITLE_FONT_SIZE, colour: textColour.strong, weight: "600", wrapWidth: MAX_WIDTH - 2 * PADDING });
    this.detail = floorText({ size: DETAIL_FONT_SIZE, colour: textColour.muted });
    this.title.resolution = window.devicePixelRatio || 1;
    this.detail.resolution = window.devicePixelRatio || 1;
    this.addChild(this.card, this.title, this.detail);
    this.visible = false;
    this.eventMode = "none";
  }

  /** `pointerPoint` is on screen; the card stays inside a view of `viewSize`. */
  show(floorWorkItem: FloorWorkItem, pointerPoint: Point, viewSize: Size): void {
    if (this.shownFloorWorkItem !== floorWorkItem) {
      this.shownFloorWorkItem = floorWorkItem;
      this.writeCard(floorWorkItem);
    }
    this.placeBesidePointer(pointerPoint, viewSize);
    this.visible = true;
  }

  private writeCard(floorWorkItem: FloorWorkItem): void {
    this.title.text = `#${floorWorkItem.iid} ${floorWorkItem.title}`;
    this.detail.text = `${days(floorWorkItem.days_in_step)} of ${days(floorWorkItem.expected_days)} days in step`;
    this.title.position.set(PADDING + TONE_STRIPE_ROOM_WIDTH, PADDING);
    this.detail.position.set(PADDING + TONE_STRIPE_ROOM_WIDTH, PADDING + this.title.height + GAP_BELOW_TITLE);
    const width: number = Math.min(MAX_WIDTH, Math.max(this.title.width, this.detail.width) + 2 * PADDING + TONE_STRIPE_ROOM_WIDTH);
    const height: number = this.detail.y + this.detail.height + PADDING;
    this.card
      .clear()
      .roundRect(0, 0, width, height, CARD_CORNER_RADIUS)
      .fill({ color: machineColour.edge, alpha: CARD_OPACITY })
      .stroke({ width: CARD_EDGE_THICKNESS, color: machineColour.slotEdge })
      .roundRect(PADDING - TONE_STRIPE_REACH_INTO_PADDING, PADDING, TONE_STRIPE_WIDTH, height - 2 * PADDING, TONE_STRIPE_CORNER_RADIUS)
      .fill(toneColour[floorWorkItem.age_tone]);
  }

  /** Right of the pointer, or left of it near the right edge of the view. */
  private placeBesidePointer(pointerPoint: Point, viewSize: Size): void {
    const width: number = this.card.width;
    const height: number = this.card.height;
    const left: number =
      pointerPoint.x + GAP_BESIDE_POINTER + width > viewSize.width ? pointerPoint.x - GAP_BESIDE_POINTER - width : pointerPoint.x + GAP_BESIDE_POINTER;
    const top: number = Math.min(viewSize.height - height - VIEW_MARGIN, Math.max(VIEW_MARGIN, pointerPoint.y + GAP_BESIDE_POINTER));
    this.position.set(Math.max(VIEW_MARGIN, left), top);
  }

  hide(): void {
    this.visible = false;
    this.shownFloorWorkItem = null;
  }
}
