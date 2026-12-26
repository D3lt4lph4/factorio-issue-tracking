// A side inlet: where a feeder's row in between the outermost ones joins the belt collecting into a merger from the side.
import { Container, Graphics } from "pixi.js";
import type { BeltJunctionLayout } from "../layout/feederLayout";
import { RAIL_LIGHT_EDGE_THICKNESS, RAIL_THICKNESS } from "./Belt";
import { type BeltColours, beltColour, TILE } from "./floorPalette";

/** How far the inlet reaches onto the collecting belt, as a share of a tile. */
const INLET_REACH_SHARE: number = 0.55;

/** The chevron: across, from the end of the inlet; down, in shares of a tile. */
const CHEVRON_BACK_INSET_WIDTH: number = 12;
const CHEVRON_TIP_INSET_WIDTH: number = 4;
const CHEVRON_TOP_Y_SHARE: number = 0.36;
const CHEVRON_TIP_Y_SHARE: number = 0.5;
const CHEVRON_BOTTOM_Y_SHARE: number = 0.64;
const CHEVRON_THICKNESS: number = 2.6;

/** The inlet's surface covers the collecting belt's west rail: the opening. */
function drawOpening(g: Graphics, { reach, beltColours }: { reach: number; beltColours: BeltColours }): void {
  g.rect(0, RAIL_THICKNESS, reach, TILE - 2 * RAIL_THICKNESS).fill(beltColours.surface);
}

function drawInletRails(g: Graphics, { reach, beltColours }: { reach: number; beltColours: BeltColours }): void {
  for (const top of [0, TILE - RAIL_THICKNESS]) {
    g.rect(0, top, reach, RAIL_THICKNESS).fill(beltColours.rail);
    g.rect(0, top, reach, RAIL_LIGHT_EDGE_THICKNESS).fill(beltColours.railLight);
  }
}

function drawInletChevron(g: Graphics, { reach, beltColours }: { reach: number; beltColours: BeltColours }): void {
  g.moveTo(reach - CHEVRON_BACK_INSET_WIDTH, TILE * CHEVRON_TOP_Y_SHARE)
    .lineTo(reach - CHEVRON_TIP_INSET_WIDTH, TILE * CHEVRON_TIP_Y_SHARE)
    .lineTo(reach - CHEVRON_BACK_INSET_WIDTH, TILE * CHEVRON_BOTTOM_Y_SHARE)
    .stroke({ width: CHEVRON_THICKNESS, color: beltColours.chevron, cap: "round", join: "round" });
}

export class BeltTee extends Container {
  private readonly inlet: Graphics = new Graphics();

  constructor(beltJunctionLayout: BeltJunctionLayout) {
    super();
    this.addChild(this.inlet);
    this.update(beltJunctionLayout);
  }

  update(beltJunctionLayout: BeltJunctionLayout): void {
    const beltColours: BeltColours = beltColour[beltJunctionLayout.state];
    this.position.set(beltJunctionLayout.rect.x * TILE, beltJunctionLayout.rect.y * TILE);
    const reach: number = TILE * INLET_REACH_SHARE;
    const g: Graphics = this.inlet.clear();
    drawOpening(g, { reach, beltColours });
    drawInletRails(g, { reach, beltColours });
    drawInletChevron(g, { reach, beltColours });
  }
}
