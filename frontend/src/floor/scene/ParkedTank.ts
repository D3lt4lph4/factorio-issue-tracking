// A parked tank of a line: a squat tank lying on its side beside the storage, holding the work items set aside to be handled later.
// It shows their count, and a pipe joins it to the storage (or, on a line without one, to the first belt).
import { Container, Graphics, type Text } from "pixi.js";
import { PARKED_PIPE_LENGTH } from "../layout/floorMeasures";
import type { Rect } from "../layout/geometry";
import type { ParkedTankLayout } from "../layout/line/lineLayout";
import { PipeSide } from "../layout/line/PipeSide";
import { countBesideLineText, OF_TOTAL_BESIDE_LINE_OFFSET_Y, ofTotalBesideLineText } from "./countBesideLine";
import { parkedColour, TILE } from "./floorPalette";
import { CLOSE_OUTLINE_GAPS, outlineBox } from "./outlines";

const PIPE_WIDTH: number = 8;
/** How far the pipe reaches under this tank. */
const PIPE_OVERLAP_ON_TANK_LENGTH: number = 4;
/** How far the pipe reaches onto what it joins the tank to, the storage or the belt. */
const PIPE_OVERLAP_ON_STORAGE_LENGTH: number = 4;
const PIPE_EDGE_THICKNESS: number = 1;

const SHELL_INSET_WIDTH: number = 3;
const SHELL_EDGE_THICKNESS: number = 2;

const HIGHLIGHT_INSET_WIDTH: number = 5;
const HIGHLIGHT_OFFSET_Y: number = 4;
const HIGHLIGHT_HEIGHT_SHARE: number = 0.3;
const HIGHLIGHT_CORNER_RADIUS_SHARE: number = 0.5;
const HIGHLIGHT_OPACITY: number = 0.6;

const BAND_POSITION_SHARES: number[] = [0.2, 0.8];
const BAND_WIDTH: number = 4;
const BAND_GAP_TO_SHELL_EDGE: number = 1;

const OUTLINE_CORNER_RADIUS: number = 12;

/** From the shell of the parked tank towards its line. */
function drawPipe(g: Graphics, { pipe, width, height }: { pipe: PipeSide; width: number; height: number }): void {
  const reach: number = PARKED_PIPE_LENGTH * TILE + PIPE_OVERLAP_ON_STORAGE_LENGTH;
  const isPipeLevel: boolean = pipe === PipeSide.Left || pipe === PipeSide.Right;
  const pipeRect: Rect = isPipeLevel
    ? { x: pipe === PipeSide.Left ? -reach : width - PIPE_OVERLAP_ON_TANK_LENGTH, y: (height - PIPE_WIDTH) / 2, w: reach + PIPE_OVERLAP_ON_TANK_LENGTH, h: PIPE_WIDTH }
    : { x: (width - PIPE_WIDTH) / 2, y: pipe === PipeSide.Top ? -reach : height - PIPE_OVERLAP_ON_TANK_LENGTH, w: PIPE_WIDTH, h: reach + PIPE_OVERLAP_ON_TANK_LENGTH };
  g.rect(pipeRect.x, pipeRect.y, pipeRect.w, pipeRect.h).fill(parkedColour.pipe).stroke({ width: PIPE_EDGE_THICKNESS, color: parkedColour.pipeDark });
}

function drawShell(g: Graphics, { width, height }: { width: number; height: number }): void {
  const radius: number = (height - 2 * SHELL_INSET_WIDTH) / 2;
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
}

function drawBands(g: Graphics, { width, height, tone }: { width: number; height: number; tone: number }): void {
  for (const positionShare of BAND_POSITION_SHARES) {
    g.rect(
      width * positionShare - BAND_WIDTH / 2,
      SHELL_INSET_WIDTH + BAND_GAP_TO_SHELL_EDGE,
      BAND_WIDTH,
      height - 2 * SHELL_INSET_WIDTH - 2 * BAND_GAP_TO_SHELL_EDGE,
    ).fill(parkedColour.bands[tone % parkedColour.bands.length]!);
  }
}

export class ParkedTank extends Container {
  private readonly body: Graphics = new Graphics();
  private readonly countText: Text;
  private readonly ofText: Text;
  private matchedWorkItemCount: number | null = null;
  private readonly outline: Graphics = new Graphics();
  private readonly hoverOutline: Graphics = new Graphics();
  layout!: ParkedTankLayout;

  constructor(parkedTankLayout: ParkedTankLayout) {
    super();
    this.countText = countBesideLineText();
    this.ofText = ofTotalBesideLineText();
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.body, this.countText, this.ofText, this.hoverOutline, this.outline);
    this.update(parkedTankLayout);
  }

  update(parkedTankLayout: ParkedTankLayout): void {
    this.layout = parkedTankLayout;
    const { rect, pipe, tone }: ParkedTankLayout = parkedTankLayout;
    const width: number = rect.w * TILE;
    const height: number = rect.h * TILE;
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g: Graphics = this.body.clear();
    // The pipe first, so the tank covers its end.
    drawPipe(g, { pipe, width, height });
    drawShell(g, { width, height });
    drawBands(g, { width, height, tone });
    this.countText.position.set(width / 2, height / 2);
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
