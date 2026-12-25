// An ore patch on the strip left of the lines: a field of ore nuggets whose size follows the count of open work items on no line
// carrying one label, its name above and the count in large figures.
import { Container, Graphics, type Text } from "pixi.js";
import type { OreLayout } from "../layout/oreLayout";
import { floorText } from "./floorText";
import { hoverColour, oreColour, selectionColour, textColour, TILE } from "./floorPalette";

/** Distance between two nuggets, in pixels. */
const PITCH = 13;

/** A number between 0 and 1 that only depends on its inputs, so a patch keeps its look from one drawing to the next. */
function scatter(column: number, row: number, seed: number): number {
  const scatteredNumber = Math.sin(column * 127.1 + row * 311.7 + seed * 74.7) * 43758.5453;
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
    this.nameText = floorText({ size: 16, colour: textColour.strong, weight: "600" });
    this.nameText.anchor.set(0, 1);
    this.countText = floorText({ size: 30, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(0.5);
    this.ofText = floorText({ size: 11, colour: textColour.strong, weight: "600" });
    this.ofText.anchor.set(0.5, 0);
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
    g.circle(radius, radius, radius).fill({ color: oreColour.ground, alpha: 0.6 });
    // Nuggets on a jittered grid inside the round patch, thinning out towards its edge.
    const cellCount = Math.floor(side / PITCH);
    for (let column = 0; column < cellCount; column += 1) {
      for (let row = 0; row < cellCount; row += 1) {
        const x = (column + 0.5 + (scatter(column, row, 1) - 0.5) * 0.7) * PITCH;
        const y = (row + 0.5 + (scatter(column, row, 2) - 0.5) * 0.7) * PITCH;
        const fromCentre = Math.hypot(x - radius, y - radius) / radius;
        if (fromCentre > 0.92 || scatter(column, row, 3) < fromCentre * 0.55) {
          continue;
        }
        const size = 2.6 + scatter(column, row, 4) * 2.6;
        g.circle(x, y, size).fill(scatter(column, row, 5) > 0.7 ? oreColour.nuggetLight : oreColour.nugget);
        g.circle(x - size * 0.3, y - size * 0.3, size * 0.35).fill({ color: 0xffffff, alpha: 0.18 });
      }
    }
    // A plate behind the count, so it reads on the nuggets.
    const plateWidth = Math.min(side - 8, 62);
    g.roundRect(radius - plateWidth / 2, radius - 19, plateWidth, 38, 7).fill({ color: 0x000000, alpha: 0.55 });

    this.nameText.text = capitalised(patch.name);
    this.nameText.position.set(1, -4);
    this.plateWidth = plateWidth;
    this.countText.position.set(radius, radius);
    this.ofText.position.set(radius, radius + 21);
    this.writeCount();

    this.outline.clear().circle(radius, radius, radius + 7).stroke({ width: 3, color: selectionColour });
    this.hoverOutline.clear().circle(radius, radius, radius + 6).stroke({ width: 2, color: hoverColour, alpha: 0.75 });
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
    if (this.countText.width > this.plateWidth - 8) {
      this.countText.scale.set((this.plateWidth - 8) / this.countText.width);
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
