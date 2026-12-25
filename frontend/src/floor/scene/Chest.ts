// A small exit chest beside a line's last station, collecting the items that left the line by that exit: its count, and the exit's name below.
import { Container, Graphics, type Text } from "pixi.js";
import { EXIT_SLOT_LENGTH } from "../layout/floorMeasures";
import type { ChestLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { chestColour, TILE, textColour } from "./floorPalette";

const SHADOW_OFFSET_X = 4;
const SHADOW_OFFSET_Y = 6;
const SHADOW_COLOUR = 0x000000;
const SHADOW_OPACITY = 0.45;

const CORNER_RADIUS = 5;
const INSET_WIDTH = 3;
const BODY_CORNER_RADIUS = 3;

const PLANK_COUNT = 3;
const PLANK_SEAM_THICKNESS = 1.2;

const LID_EDGE_HEIGHT_SHARE = 0.3;
const LID_EDGE_THICKNESS = 2;
const LID_SHADOW_THICKNESS = 1.5;
const LID_SHADOW_COLOUR = 0x000000;
const LID_SHADOW_OPACITY = 0.35;

const BAND_POSITION_SHARES = [0.18, 0.82];
const BAND_WIDTH = 4;
const BAND_OPACITY = 0.85;

const HIGHLIGHT_THICKNESS = 1.5;
const HIGHLIGHT_COLOUR = 0xffffff;
const HIGHLIGHT_OPACITY = 0.12;

const RIVET_INSET_WIDTH = 4;
const RIVET_RADIUS = 1.4;

const LABEL_FONT_SIZE = 12;
const LABEL_GAP_BELOW_CHEST = 4;
/** Between the end of a label and the next chest's slot, in tiles. */
const LABEL_GAP_BEFORE_NEXT_SLOT = 0.4;

/** A text anchored here is centred on its position. */
const CENTRE_ANCHOR_SHARE = 0.5;
const COUNT_FONT_SIZE = 15;
const COUNT_POSITION_SHARE = 0.62;

export class Chest extends Container {
  private readonly crate = new Graphics();
  private readonly labelText: Text;
  private readonly countText: Text;

  constructor(chestLayout: ChestLayout) {
    super();
    this.labelText = floorText({ size: LABEL_FONT_SIZE, colour: textColour.muted, wrapWidth: (EXIT_SLOT_LENGTH - LABEL_GAP_BEFORE_NEXT_SLOT) * TILE });
    this.countText = floorText({ size: COUNT_FONT_SIZE, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(CENTRE_ANCHOR_SHARE);
    this.addChild(this.crate, this.labelText, this.countText);
    this.update(chestLayout);
  }

  update(chestLayout: ChestLayout): void {
    const { rect } = chestLayout;
    const width = rect.w * TILE;
    const height = rect.h * TILE;
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g = this.crate.clear();
    g.roundRect(SHADOW_OFFSET_X, SHADOW_OFFSET_Y, width, height, CORNER_RADIUS).fill({ color: SHADOW_COLOUR, alpha: SHADOW_OPACITY });
    g.roundRect(0, 0, width, height, CORNER_RADIUS).fill(chestColour.band);
    g.roundRect(INSET_WIDTH, INSET_WIDTH, width - 2 * INSET_WIDTH, height - 2 * INSET_WIDTH, BODY_CORNER_RADIUS).fill(chestColour.body);
    for (let plankIndex = 1; plankIndex < PLANK_COUNT; plankIndex += 1) {
      const y = INSET_WIDTH + ((height - 2 * INSET_WIDTH) * plankIndex) / PLANK_COUNT;
      g.rect(INSET_WIDTH, y - PLANK_SEAM_THICKNESS / 2, width - 2 * INSET_WIDTH, PLANK_SEAM_THICKNESS).fill(chestColour.seam);
    }
    g.rect(INSET_WIDTH, height * LID_EDGE_HEIGHT_SHARE, width - 2 * INSET_WIDTH, LID_EDGE_THICKNESS).fill(chestColour.band);
    g.rect(INSET_WIDTH, height * LID_EDGE_HEIGHT_SHARE + LID_EDGE_THICKNESS, width - 2 * INSET_WIDTH, LID_SHADOW_THICKNESS).fill({
      color: LID_SHADOW_COLOUR,
      alpha: LID_SHADOW_OPACITY,
    });
    for (const positionShare of BAND_POSITION_SHARES) {
      g.rect(width * positionShare - BAND_WIDTH / 2, INSET_WIDTH, BAND_WIDTH, height - 2 * INSET_WIDTH).fill({ color: chestColour.band, alpha: BAND_OPACITY });
    }
    g.rect(INSET_WIDTH, INSET_WIDTH, width - 2 * INSET_WIDTH, HIGHLIGHT_THICKNESS).fill({ color: HIGHLIGHT_COLOUR, alpha: HIGHLIGHT_OPACITY });
    for (const [x, y] of [
      [INSET_WIDTH + RIVET_INSET_WIDTH, INSET_WIDTH + RIVET_INSET_WIDTH],
      [width - INSET_WIDTH - RIVET_INSET_WIDTH, INSET_WIDTH + RIVET_INSET_WIDTH],
      [INSET_WIDTH + RIVET_INSET_WIDTH, height - INSET_WIDTH - RIVET_INSET_WIDTH],
      [width - INSET_WIDTH - RIVET_INSET_WIDTH, height - INSET_WIDTH - RIVET_INSET_WIDTH],
    ] as const) {
      g.circle(x, y, RIVET_RADIUS).fill(chestColour.rivet);
    }

    this.labelText.text = chestLayout.label;
    this.labelText.position.set(0, height + LABEL_GAP_BELOW_CHEST);
    this.countText.position.set(width / 2, height * COUNT_POSITION_SHARE);
    this.countText.text = String(chestLayout.count);
  }
}
