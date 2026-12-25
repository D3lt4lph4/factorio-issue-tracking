// A parked tank of a line: a squat tank lying on its side beside the storage, holding the work items set aside to be handled later.
// It shows their count, and a pipe joins it to the storage (or, on a line without one, to the first belt).
import { Container, Graphics, type Text } from "pixi.js";
import { PARKED_PIPE_LENGTH } from "../layout/floorMeasures";
import type { ParkedTankLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { hoverColour, parkedColour, selectionColour, textColour, TILE } from "./floorPalette";

const PIPE_WIDTH = 8;

export class ParkedTank extends Container {
  private readonly body = new Graphics();
  private readonly countText: Text;
  private readonly ofText: Text;
  private matchedCount: number | null = null;
  private readonly outline = new Graphics();
  private readonly hoverOutline = new Graphics();
  layout!: ParkedTankLayout;

  constructor(parkedTankLayout: ParkedTankLayout) {
    super();
    this.countText = floorText({ size: 20, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(0.5);
    this.ofText = floorText({ size: 10, colour: textColour.strong, weight: "600" });
    this.ofText.anchor.set(0.5, 0);
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.body, this.countText, this.ofText, this.hoverOutline, this.outline);
    this.update(parkedTankLayout);
  }

  update(parkedTankLayout: ParkedTankLayout): void {
    this.layout = parkedTankLayout;
    const { rect, pipe, tone } = parkedTankLayout;
    const width = rect.w * TILE;
    const height = rect.h * TILE;
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g = this.body.clear();
    // The pipe first, so the tank covers its end.
    const reach = PARKED_PIPE_LENGTH * TILE + 4;
    const across = pipe === "left" || pipe === "right";
    const pipeRect = across
      ? { x: pipe === "left" ? -reach : width - 4, y: (height - PIPE_WIDTH) / 2, w: reach + 4, h: PIPE_WIDTH }
      : { x: (width - PIPE_WIDTH) / 2, y: pipe === "top" ? -reach : height - 4, w: PIPE_WIDTH, h: reach + 4 };
    g.rect(pipeRect.x, pipeRect.y, pipeRect.w, pipeRect.h).fill(parkedColour.pipe).stroke({ width: 1, color: parkedColour.pipeDark });

    const insetWidth = 3;
    const radius = (height - 2 * insetWidth) / 2;
    g.roundRect(insetWidth, insetWidth, width - 2 * insetWidth, height - 2 * insetWidth, radius).fill(parkedColour.shell).stroke({ width: 2, color: parkedColour.shellDark });
    g.roundRect(insetWidth + 5, insetWidth + 4, width - 2 * insetWidth - 10, (height - 2 * insetWidth) * 0.3, radius * 0.5).fill({ color: parkedColour.shellLight, alpha: 0.6 });
    for (const share of [0.2, 0.8]) {
      g.rect(width * share - 2, insetWidth + 1, 4, height - 2 * insetWidth - 2).fill(parkedColour.bands[tone % parkedColour.bands.length]!);
    }
    this.countText.position.set(width / 2, height / 2);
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
