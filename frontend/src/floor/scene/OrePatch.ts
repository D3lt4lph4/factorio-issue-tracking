// An ore patch on the strip left of the lines: a field of ore nuggets whose size follows the count of open work items on no line
// carrying one label, its name above and the count in large figures.
import { Container, Graphics, type Text } from "pixi.js";
import type { OreLayout } from "../layout/oreLayout";
import { capitalised } from "./capitalised";
import { CENTRE_ANCHOR_SHARE } from "./centreAnchor";
import { floorText } from "./floorText";
import { oreColour, textColour, TILE } from "./floorPalette";
import { GAP_UNDER_NAME, NAME_OFFSET_X, nameText } from "./nameText";
import { outlineDisc } from "./outlines";

const SCATTER_COLUMN_FACTOR: number = 127.1;
const SCATTER_ROW_FACTOR: number = 311.7;
const SCATTER_SEED_FACTOR: number = 74.7;
const SCATTER_SINE_SCALE: number = 43758.5453;
/** `scatter` gives numbers from 0 to 1, around this one. */
const SCATTER_MIDDLE: number = 0.5;
/** One seed for each thing scattered about a nugget, so that they vary independently. */
const NUGGET_SEED: Record<"x" | "y" | "presence" | "radius" | "colour", number> = { x: 1, y: 2, presence: 3, radius: 4, colour: 5 };

const GROUND_OPACITY: number = 0.6;

/** Distance between two nuggets, in pixels. */
const PITCH: number = 13;
const CELL_CENTRE_SHARE: number = 0.5;
/** The part of its cell a nugget's centre may lie in. */
const NUGGET_JITTER_SHARE: number = 0.7;
/** No nugget lies further from the centre than this share of the patch's radius. */
const NUGGET_REACH_SHARE: number = 0.92;
/** The share of the nuggets missing, growing from none at the patch's centre to this at its edge. */
const MISSING_NUGGET_SHARE_AT_EDGE: number = 0.55;
const NUGGET_MINIMUM_RADIUS: number = 2.6;
/** How much larger than the smallest nugget the largest is. */
const NUGGET_RADIUS_GROWTH: number = 2.6;
/** The share of the nuggets in the plain colour; the others are light. */
const PLAIN_NUGGET_SHARE: number = 0.7;

/** The glint of a nugget: its offset and its radius are shares of the nugget's radius. */
const GLINT_OFFSET_SHARE: number = 0.3;
const GLINT_RADIUS_SHARE: number = 0.35;
const GLINT_COLOUR: number = 0xffffff;
const GLINT_OPACITY: number = 0.18;

const PLATE_MAXIMUM_WIDTH: number = 62;
/** The room kept free beside the plate on a small patch, both sides together. */
const PLATE_SIDE_GAPS_WIDTH: number = 8;
const PLATE_HEIGHT: number = 38;
const PLATE_CORNER_RADIUS: number = 7;
const PLATE_COLOUR: number = 0x000000;
const PLATE_OPACITY: number = 0.55;

const COUNT_FONT_SIZE: number = 30;
/** The room kept free beside the count on its plate, both sides together. */
const COUNT_SIDE_GAPS_WIDTH: number = 8;
const OF_TOTAL_FONT_SIZE: number = 11;
/** From the middle of the count to the top of the "of <total>" under it. */
const OF_TOTAL_OFFSET_Y: number = 21;

/** A number between 0 and 1 that only depends on its inputs, so a patch keeps its look from one drawing to the next. */
function scatter(column: number, row: number, seed: number): number {
  const scatteredNumber: number = Math.sin(column * SCATTER_COLUMN_FACTOR + row * SCATTER_ROW_FACTOR + seed * SCATTER_SEED_FACTOR) * SCATTER_SINE_SCALE;
  return scatteredNumber - Math.floor(scatteredNumber);
}

function drawOreGround(g: Graphics, radius: number): void {
  g.circle(radius, radius, radius).fill({ color: oreColour.ground, alpha: GROUND_OPACITY });
}

/** Nuggets on a jittered grid inside the round patch, thinning out towards its edge. */
function drawNuggets(g: Graphics, sideLength: number): void {
  const radius: number = sideLength / 2;
  const cellCount: number = Math.floor(sideLength / PITCH);
  for (let column: number = 0; column < cellCount; column += 1) {
    for (let row: number = 0; row < cellCount; row += 1) {
      const x: number = (column + CELL_CENTRE_SHARE + (scatter(column, row, NUGGET_SEED.x) - SCATTER_MIDDLE) * NUGGET_JITTER_SHARE) * PITCH;
      const y: number = (row + CELL_CENTRE_SHARE + (scatter(column, row, NUGGET_SEED.y) - SCATTER_MIDDLE) * NUGGET_JITTER_SHARE) * PITCH;
      const fromCentre: number = Math.hypot(x - radius, y - radius) / radius;
      if (fromCentre > NUGGET_REACH_SHARE || scatter(column, row, NUGGET_SEED.presence) < fromCentre * MISSING_NUGGET_SHARE_AT_EDGE) {
        continue;
      }
      const size: number = NUGGET_MINIMUM_RADIUS + scatter(column, row, NUGGET_SEED.radius) * NUGGET_RADIUS_GROWTH;
      g.circle(x, y, size).fill(scatter(column, row, NUGGET_SEED.colour) > PLAIN_NUGGET_SHARE ? oreColour.nuggetLight : oreColour.nugget);
      g.circle(x - size * GLINT_OFFSET_SHARE, y - size * GLINT_OFFSET_SHARE, size * GLINT_RADIUS_SHARE).fill({ color: GLINT_COLOUR, alpha: GLINT_OPACITY });
    }
  }
}

/** A plate behind the count, so it reads on the nuggets. */
function drawCountPlate(g: Graphics, { radius, plateWidth }: { radius: number; plateWidth: number }): void {
  g.roundRect(radius - plateWidth / 2, radius - PLATE_HEIGHT / 2, plateWidth, PLATE_HEIGHT, PLATE_CORNER_RADIUS).fill({
    color: PLATE_COLOUR,
    alpha: PLATE_OPACITY,
  });
}

export class OrePatch extends Container {
  private readonly field: Graphics = new Graphics();
  private readonly nameText: Text;
  private readonly countText: Text;
  private readonly ofText: Text;
  private matchedWorkItemCount: number | null = null;
  private plateWidth: number = 0;
  private readonly outline: Graphics = new Graphics();
  private readonly hoverOutline: Graphics = new Graphics();
  layout!: OreLayout;

  constructor(oreLayout: OreLayout) {
    super();
    this.nameText = nameText();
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
    const { rect, patch }: OreLayout = oreLayout;
    const sideLength: number = rect.w * TILE;
    const radius: number = sideLength / 2;
    this.position.set(rect.x * TILE, rect.y * TILE);
    this.plateWidth = Math.min(sideLength - PLATE_SIDE_GAPS_WIDTH, PLATE_MAXIMUM_WIDTH);

    const g: Graphics = this.field.clear();
    drawOreGround(g, radius);
    drawNuggets(g, sideLength);
    drawCountPlate(g, { radius, plateWidth: this.plateWidth });

    this.writeName(patch.name);
    this.placeCount(radius);

    outlineDisc({ selectionOutline: this.outline, hoverOutline: this.hoverOutline }, radius);
  }

  private writeName(patchName: string): void {
    this.nameText.text = capitalised(patchName);
    this.nameText.position.set(NAME_OFFSET_X, -GAP_UNDER_NAME);
  }

  private placeCount(radius: number): void {
    this.countText.position.set(radius, radius);
    this.ofText.position.set(radius, radius + OF_TOTAL_OFFSET_Y);
    this.writeCount();
  }

  /** How many of the patch's items match the active filters; null when no filter is on, and the count is the total. */
  setMatchedWorkItemCount(matchedWorkItemCount: number | null): void {
    this.matchedWorkItemCount = matchedWorkItemCount;
    this.writeCount();
  }

  private writeCount(): void {
    const totalWorkItemCount: number = this.layout.patch.work_item_count;
    this.countText.text = String(this.matchedWorkItemCount ?? totalWorkItemCount);
    this.countText.scale.set(1);
    if (this.countText.width > this.plateWidth - COUNT_SIDE_GAPS_WIDTH) {
      this.countText.scale.set((this.plateWidth - COUNT_SIDE_GAPS_WIDTH) / this.countText.width);
    }
    this.ofText.text = this.matchedWorkItemCount === null ? "" : `of ${totalWorkItemCount}`;
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }

  setHovered(hovered: boolean): void {
    this.hoverOutline.visible = hovered;
  }
}
