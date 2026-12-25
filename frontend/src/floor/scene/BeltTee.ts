// A side inlet: where a feeder's row in between the outermost ones joins the belt collecting into a merger from the side.
import { Container, Graphics } from "pixi.js";
import type { BeltJunctionLayout } from "../layout/feederLayout";
import { RAIL_THICKNESS } from "./Belt";
import { beltColour, TILE } from "./floorPalette";

export class BeltTee extends Container {
  private readonly inlet = new Graphics();

  constructor(beltJunctionLayout: BeltJunctionLayout) {
    super();
    this.addChild(this.inlet);
    this.update(beltJunctionLayout);
  }

  update(beltJunctionLayout: BeltJunctionLayout): void {
    const colour = beltColour[beltJunctionLayout.state];
    this.position.set(beltJunctionLayout.rect.x * TILE, beltJunctionLayout.rect.y * TILE);
    const reach = TILE * 0.55;
    const g = this.inlet.clear();
    // The inlet's surface covers the collecting belt's west rail: the opening.
    g.rect(0, RAIL_THICKNESS, reach, TILE - 2 * RAIL_THICKNESS).fill(colour.surface);
    for (const top of [0, TILE - RAIL_THICKNESS]) {
      g.rect(0, top, reach, RAIL_THICKNESS).fill(colour.rail);
      g.rect(0, top, reach, 1.2).fill(colour.railLight);
    }
    g.moveTo(reach - 12, TILE * 0.36)
      .lineTo(reach - 4, TILE * 0.5)
      .lineTo(reach - 12, TILE * 0.64)
      .stroke({ width: 2.6, color: colour.chevron, cap: "round", join: "round" });
  }
}
