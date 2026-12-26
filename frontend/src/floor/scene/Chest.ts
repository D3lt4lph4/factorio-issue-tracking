// A small exit chest beside a line's last station, collecting the items that left the line by that exit: its count, and the exit's name below.
import { Container, Graphics, type Text } from "pixi.js";
import { EXIT_NAME_WIDTH } from "../layout/floorMeasures";
import type { ChestLayout } from "../layout/line/lineLayout";
import { FLOOR_SHADOW_OPACITY } from "./castShadow";
import { CENTRE_ANCHOR_SHARE } from "./centreAnchor";
import { floorText } from "./floorText";
import { chestColour, highlightColour, shadowColour, TILE, textColour } from "./floorPalette";

const SHADOW_OFFSET_X: number = 4;
const SHADOW_OFFSET_Y: number = 6;

const CORNER_RADIUS: number = 5;
const INSET_WIDTH: number = 3;
const BODY_CORNER_RADIUS: number = 3;

const PLANK_COUNT: number = 3;
const PLANK_SEAM_THICKNESS: number = 1.2;

const LID_EDGE_HEIGHT_SHARE: number = 0.3;
const LID_EDGE_THICKNESS: number = 2;
const LID_SHADOW_THICKNESS: number = 1.5;
const LID_SHADOW_OPACITY: number = 0.35;

const BAND_POSITION_SHARES: number[] = [0.18, 0.82];
const BAND_WIDTH: number = 4;
const BAND_OPACITY: number = 0.85;

const HIGHLIGHT_THICKNESS: number = 1.5;
const HIGHLIGHT_OPACITY: number = 0.12;

const RIVET_INSET_WIDTH: number = 4;
const RIVET_RADIUS: number = 1.4;

const LABEL_FONT_SIZE: number = 12;
const LABEL_GAP_BELOW_CHEST: number = 4;

const COUNT_FONT_SIZE: number = 15;
const COUNT_POSITION_SHARE: number = 0.62;

function drawBox(g: Graphics, { width, height }: { width: number; height: number }): void {
  g.roundRect(SHADOW_OFFSET_X, SHADOW_OFFSET_Y, width, height, CORNER_RADIUS).fill({ color: shadowColour, alpha: FLOOR_SHADOW_OPACITY });
  g.roundRect(0, 0, width, height, CORNER_RADIUS).fill(chestColour.band);
  g.roundRect(INSET_WIDTH, INSET_WIDTH, width - 2 * INSET_WIDTH, height - 2 * INSET_WIDTH, BODY_CORNER_RADIUS).fill(chestColour.body);
}

function drawPlankSeams(g: Graphics, { width, height }: { width: number; height: number }): void {
  for (let plankIndex: number = 1; plankIndex < PLANK_COUNT; plankIndex += 1) {
    const y: number = INSET_WIDTH + ((height - 2 * INSET_WIDTH) * plankIndex) / PLANK_COUNT;
    g.rect(INSET_WIDTH, y - PLANK_SEAM_THICKNESS / 2, width - 2 * INSET_WIDTH, PLANK_SEAM_THICKNESS).fill(chestColour.seam);
  }
}

function drawLidEdge(g: Graphics, { width, height }: { width: number; height: number }): void {
  g.rect(INSET_WIDTH, height * LID_EDGE_HEIGHT_SHARE, width - 2 * INSET_WIDTH, LID_EDGE_THICKNESS).fill(chestColour.band);
  g.rect(INSET_WIDTH, height * LID_EDGE_HEIGHT_SHARE + LID_EDGE_THICKNESS, width - 2 * INSET_WIDTH, LID_SHADOW_THICKNESS).fill({
    color: shadowColour,
    alpha: LID_SHADOW_OPACITY,
  });
}

function drawIronBands(g: Graphics, { width, height }: { width: number; height: number }): void {
  for (const positionShare of BAND_POSITION_SHARES) {
    g.rect(width * positionShare - BAND_WIDTH / 2, INSET_WIDTH, BAND_WIDTH, height - 2 * INSET_WIDTH).fill({ color: chestColour.band, alpha: BAND_OPACITY });
  }
}

function drawTopHighlight(g: Graphics, width: number): void {
  g.rect(INSET_WIDTH, INSET_WIDTH, width - 2 * INSET_WIDTH, HIGHLIGHT_THICKNESS).fill({ color: highlightColour, alpha: HIGHLIGHT_OPACITY });
}

function drawRivets(g: Graphics, { width, height }: { width: number; height: number }): void {
  for (const [x, y] of [
    [INSET_WIDTH + RIVET_INSET_WIDTH, INSET_WIDTH + RIVET_INSET_WIDTH],
    [width - INSET_WIDTH - RIVET_INSET_WIDTH, INSET_WIDTH + RIVET_INSET_WIDTH],
    [INSET_WIDTH + RIVET_INSET_WIDTH, height - INSET_WIDTH - RIVET_INSET_WIDTH],
    [width - INSET_WIDTH - RIVET_INSET_WIDTH, height - INSET_WIDTH - RIVET_INSET_WIDTH],
  ] as const) {
    g.circle(x, y, RIVET_RADIUS).fill(chestColour.rivet);
  }
}

export class Chest extends Container {
  private readonly crate: Graphics = new Graphics();
  private readonly labelText: Text;
  private readonly countText: Text;

  constructor(chestLayout: ChestLayout) {
    super();
    this.labelText = floorText({ size: LABEL_FONT_SIZE, colour: textColour.muted, wrapWidth: EXIT_NAME_WIDTH * TILE });
    this.countText = floorText({ size: COUNT_FONT_SIZE, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(CENTRE_ANCHOR_SHARE);
    this.addChild(this.crate, this.labelText, this.countText);
    this.update(chestLayout);
  }

  update(chestLayout: ChestLayout): void {
    const { rect }: ChestLayout = chestLayout;
    const width: number = rect.w * TILE;
    const height: number = rect.h * TILE;
    this.position.set(rect.x * TILE, rect.y * TILE);
    this.drawCrate({ width, height });
    this.writeTexts(chestLayout, { width, height });
  }

  private drawCrate({ width, height }: { width: number; height: number }): void {
    const g: Graphics = this.crate.clear();
    drawBox(g, { width, height });
    drawPlankSeams(g, { width, height });
    drawLidEdge(g, { width, height });
    drawIronBands(g, { width, height });
    drawTopHighlight(g, width);
    drawRivets(g, { width, height });
  }

  private writeTexts({ label, count }: ChestLayout, { width, height }: { width: number; height: number }): void {
    this.labelText.text = label;
    this.labelText.position.set(0, height + LABEL_GAP_BELOW_CHEST);
    this.countText.position.set(width / 2, height * COUNT_POSITION_SHARE);
    this.countText.text = String(count);
  }
}
