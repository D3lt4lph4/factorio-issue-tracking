// An ore patch on the strip left of the lines: a field of ore nuggets whose size follows the count of open work items on no line
// carrying one label, its name above and the count in large figures.
import { Container, Graphics, type Text } from "pixi.js";
import type { OreLayout } from "../layout/oreLayout";
import { floorText } from "./floorText";
import { hoverColour, oreColour, selectionColour, textColour, TILE } from "./floorPalette";

const SCATTER_COLUMN_FACTOR = 127.1;
const SCATTER_ROW_FACTOR = 311.7;
const SCATTER_SEED_FACTOR = 74.7;
const SCATTER_SINE_SCALE = 43758.5453;
/** `scatter` gives numbers from 0 to 1, around this one. */
const SCATTER_MIDDLE = 0.5;
/** One seed for each thing scattered about a nugget, so that they vary independently. */
const NUGGET_SEED = { x: 1, y: 2, presence: 3, radius: 4, colour: 5 };

const GROUND_OPACITY = 0.6;

/** Distance between two nuggets, in pixels. */
const PITCH = 13;
const CELL_CENTRE_SHARE = 0.5;
/** The part of its cell a nugget's centre may lie in. */
const NUGGET_JITTER_SHARE = 0.7;
/** No nugget lies further from the centre than this share of the patch's radius. */
const NUGGET_REACH_SHARE = 0.92;
/** The share of the nuggets missing, growing from none at the patch's centre to this at its edge. */
const MISSING_NUGGET_SHARE_AT_EDGE = 0.55;
const NUGGET_MINIMUM_RADIUS = 2.6;
/** How much larger than the smallest nugget the largest is. */
const NUGGET_RADIUS_GROWTH = 2.6;
/** The share of the nuggets in the plain colour; the others are light. */
const PLAIN_NUGGET_SHARE = 0.7;

/** The glint of a nugget: its offset and its radius are shares of the nugget's radius. */
const GLINT_OFFSET_SHARE = 0.3;
const GLINT_RADIUS_SHARE = 0.35;
const GLINT_COLOUR = 0xffffff;
const GLINT_OPACITY = 0.18;

const PLATE_MAXIMUM_WIDTH = 62;
/** The room kept free beside the plate on a small patch, both sides together. */
const PLATE_SIDE_GAPS_WIDTH = 8;
const PLATE_HEIGHT = 38;
const PLATE_CORNER_RADIUS = 7;
const PLATE_COLOUR = 0x000000;
const PLATE_OPACITY = 0.55;

const NAME_FONT_SIZE = 16;
const NAME_OFFSET_X = 1;
const NAME_GAP_ABOVE_PATCH = 4;

/** A text anchored here is centred on its position. */
const CENTRE_ANCHOR_SHARE = 0.5;
const COUNT_FONT_SIZE = 30;
/** The room kept free beside the count on its plate, both sides together. */
const COUNT_SIDE_GAPS_WIDTH = 8;
const OF_TOTAL_FONT_SIZE = 11;
/** From the middle of the count to the top of the "of <total>" under it. */
const OF_TOTAL_OFFSET_Y = 21;

const SELECTION_OUTLINE = { gap: 7, thickness: 3 };
const HOVER_OUTLINE = { gap: 6, thickness: 2, opacity: 0.75 };

/** A number between 0 and 1 that only depends on its inputs, so a patch keeps its look from one drawing to the next. */
function scatter(column: number, row: number, seed: number): number {
  const scatteredNumber = Math.sin(column * SCATTER_COLUMN_FACTOR + row * SCATTER_ROW_FACTOR + seed * SCATTER_SEED_FACTOR) * SCATTER_SINE_SCALE;
  return scatteredNumber - Math.floor(scatteredNumber);
}

function capitalised(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export class OrePatch extends Container {
  private readonly field = new Graphics();
  private readonly nameText: Text;
  private readonly countText: Text;
  private readonly ofText: Text;
  private matchedCount: number | null = null;
  private plateWidth = 0;
  private readonly outline = new Graphics();
  private readonly hoverOutline = new Graphics();
  layout!: OreLayout;

  constructor(oreLayout: OreLayout) {
    super();
    this.nameText = floorText({ size: NAME_FONT_SIZE, colour: textColour.strong, weight: "600" });
    this.nameText.anchor.set(0, 1);
    this.countText = floorText({ size: COUNT_FONT_SIZE, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(CENTRE_ANCHOR_SHARE);
    this.ofText = floorText({ size: OF_TOTAL_FONT_SIZE, colour: textColour.strong, weight: "600" });
    this.ofText.anchor.set(CENTRE_ANCHOR_SHARE, 0);
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.field, this.nameText, this.countText, this.ofText, this.hoverOutline, this.outline);
    this.update(oreLayout);
  }

  update(oreLayout: OreLayout): void {
    this.layout = oreLayout;
    const { rect, patch } = oreLayout;
    const side = rect.w * TILE;
    const radius = side / 2;
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g = this.field.clear();
    g.circle(radius, radius, radius).fill({ color: oreColour.ground, alpha: GROUND_OPACITY });
    // Nuggets on a jittered grid inside the round patch, thinning out towards its edge.
    const cellCount = Math.floor(side / PITCH);
    for (let column = 0; column < cellCount; column += 1) {
      for (let row = 0; row < cellCount; row += 1) {
        const x = (column + CELL_CENTRE_SHARE + (scatter(column, row, NUGGET_SEED.x) - SCATTER_MIDDLE) * NUGGET_JITTER_SHARE) * PITCH;
        const y = (row + CELL_CENTRE_SHARE + (scatter(column, row, NUGGET_SEED.y) - SCATTER_MIDDLE) * NUGGET_JITTER_SHARE) * PITCH;
        const fromCentre = Math.hypot(x - radius, y - radius) / radius;
        if (fromCentre > NUGGET_REACH_SHARE || scatter(column, row, NUGGET_SEED.presence) < fromCentre * MISSING_NUGGET_SHARE_AT_EDGE) {
          continue;
        }
        const size = NUGGET_MINIMUM_RADIUS + scatter(column, row, NUGGET_SEED.radius) * NUGGET_RADIUS_GROWTH;
        g.circle(x, y, size).fill(scatter(column, row, NUGGET_SEED.colour) > PLAIN_NUGGET_SHARE ? oreColour.nuggetLight : oreColour.nugget);
        g.circle(x - size * GLINT_OFFSET_SHARE, y - size * GLINT_OFFSET_SHARE, size * GLINT_RADIUS_SHARE).fill({ color: GLINT_COLOUR, alpha: GLINT_OPACITY });
      }
    }
    // A plate behind the count, so it reads on the nuggets.
    const plateWidth = Math.min(side - PLATE_SIDE_GAPS_WIDTH, PLATE_MAXIMUM_WIDTH);
    g.roundRect(radius - plateWidth / 2, radius - PLATE_HEIGHT / 2, plateWidth, PLATE_HEIGHT, PLATE_CORNER_RADIUS).fill({
      color: PLATE_COLOUR,
      alpha: PLATE_OPACITY,
    });

    this.nameText.text = capitalised(patch.name);
    this.nameText.position.set(NAME_OFFSET_X, -NAME_GAP_ABOVE_PATCH);
    this.plateWidth = plateWidth;
    this.countText.position.set(radius, radius);
    this.ofText.position.set(radius, radius + OF_TOTAL_OFFSET_Y);
    this.writeCount();

    this.outline.clear().circle(radius, radius, radius + SELECTION_OUTLINE.gap).stroke({ width: SELECTION_OUTLINE.thickness, color: selectionColour });
    this.hoverOutline
      .clear()
      .circle(radius, radius, radius + HOVER_OUTLINE.gap)
      .stroke({ width: HOVER_OUTLINE.thickness, color: hoverColour, alpha: HOVER_OUTLINE.opacity });
  }

  /** How many of the patch's items match the active filters; null when no filter is on, and the count is the total. */
  setMatched(matchedCount: number | null): void {
    this.matchedCount = matchedCount;
    this.writeCount();
  }

  private writeCount(): void {
    const total = this.layout.patch.work_item_count;
    this.countText.text = String(this.matchedCount ?? total);
    this.countText.scale.set(1);
    if (this.countText.width > this.plateWidth - COUNT_SIDE_GAPS_WIDTH) {
      this.countText.scale.set((this.plateWidth - COUNT_SIDE_GAPS_WIDTH) / this.countText.width);
    }
    this.ofText.text = this.matchedCount === null ? "" : `of ${total}`;
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }

  setHovered(hovered: boolean): void {
    this.hoverOutline.visible = hovered;
  }
}
