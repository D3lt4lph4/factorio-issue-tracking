// A parked tank of a line: a squat tank lying on its side beside the storage, holding the work items set aside to be handled later.
// It shows their count, and a pipe joins it to the storage (or, on a line without one, to the first belt).
import { Container, Graphics, type Text } from "pixi.js";
import { PARKED_PIPE_LENGTH } from "../layout/floorMeasures";
import type { ParkedTankLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { hoverColour, parkedColour, selectionColour, textColour, TILE } from "./floorPalette";

const PIPE_WIDTH = 8;
/** How far the pipe reaches under this tank. */
const PIPE_OVERLAP_ON_TANK_LENGTH = 4;
/** How far the pipe reaches onto what it joins the tank to, the storage or the belt. */
const PIPE_OVERLAP_ON_STORAGE_LENGTH = 4;
const PIPE_EDGE_THICKNESS = 1;

const SHELL_INSET_WIDTH = 3;
const SHELL_EDGE_THICKNESS = 2;

const HIGHLIGHT_INSET_WIDTH = 5;
const HIGHLIGHT_OFFSET_Y = 4;
const HIGHLIGHT_HEIGHT_SHARE = 0.3;
const HIGHLIGHT_CORNER_RADIUS_SHARE = 0.5;
const HIGHLIGHT_OPACITY = 0.6;

const BAND_POSITION_SHARES = [0.2, 0.8];
const BAND_WIDTH = 4;
const BAND_GAP_TO_SHELL_EDGE = 1;

/** A text anchored here is centred on its position. */
const CENTRE_ANCHOR_SHARE = 0.5;
const COUNT_FONT_SIZE = 20;
const OF_TOTAL_FONT_SIZE = 10;
/** From the middle of the count to the top of the "of <total>" under it. */
const OF_TOTAL_OFFSET_Y = 9;

const SELECTION_OUTLINE = { gap: 5, cornerRadius: 12, thickness: 3 };
const HOVER_OUTLINE = { gap: 4, cornerRadius: 12, thickness: 2, opacity: 0.75 };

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
    this.countText = floorText({ size: COUNT_FONT_SIZE, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(CENTRE_ANCHOR_SHARE);
    this.ofText = floorText({ size: OF_TOTAL_FONT_SIZE, colour: textColour.strong, weight: "600" });
    this.ofText.anchor.set(CENTRE_ANCHOR_SHARE, 0);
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
    const reach = PARKED_PIPE_LENGTH * TILE + PIPE_OVERLAP_ON_STORAGE_LENGTH;
    const across = pipe === "left" || pipe === "right";
    const pipeRect = across
      ? { x: pipe === "left" ? -reach : width - PIPE_OVERLAP_ON_TANK_LENGTH, y: (height - PIPE_WIDTH) / 2, w: reach + PIPE_OVERLAP_ON_TANK_LENGTH, h: PIPE_WIDTH }
      : { x: (width - PIPE_WIDTH) / 2, y: pipe === "top" ? -reach : height - PIPE_OVERLAP_ON_TANK_LENGTH, w: PIPE_WIDTH, h: reach + PIPE_OVERLAP_ON_TANK_LENGTH };
    g.rect(pipeRect.x, pipeRect.y, pipeRect.w, pipeRect.h).fill(parkedColour.pipe).stroke({ width: PIPE_EDGE_THICKNESS, color: parkedColour.pipeDark });

    const radius = (height - 2 * SHELL_INSET_WIDTH) / 2;
    g.roundRect(SHELL_INSET_WIDTH, SHELL_INSET_WIDTH, width - 2 * SHELL_INSET_WIDTH, height - 2 * SHELL_INSET_WIDTH, radius)
      .fill(parkedColour.shell)
      .stroke({ width: SHELL_EDGE_THICKNESS, color: parkedColour.shellDark });
    g.roundRect(
      SHELL_INSET_WIDTH + HIGHLIGHT_INSET_WIDTH,
      SHELL_INSET_WIDTH + HIGHLIGHT_OFFSET_Y,
      width - 2 * SHELL_INSET_WIDTH - 2 * HIGHLIGHT_INSET_WIDTH,
      (height - 2 * SHELL_INSET_WIDTH) * HIGHLIGHT_HEIGHT_SHARE,
      radius * HIGHLIGHT_CORNER_RADIUS_SHARE,
    ).fill({ color: parkedColour.shellLight, alpha: HIGHLIGHT_OPACITY });
    for (const positionShare of BAND_POSITION_SHARES) {
      g.rect(
        width * positionShare - BAND_WIDTH / 2,
        SHELL_INSET_WIDTH + BAND_GAP_TO_SHELL_EDGE,
        BAND_WIDTH,
        height - 2 * SHELL_INSET_WIDTH - 2 * BAND_GAP_TO_SHELL_EDGE,
      ).fill(parkedColour.bands[tone % parkedColour.bands.length]!);
    }
    this.countText.position.set(width / 2, height / 2);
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
