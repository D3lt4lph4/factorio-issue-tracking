// A merger: the housing where belts from the lines feeding a line join onto that line's first belt.
import { Container, Graphics } from "pixi.js";
import type { MergerLayout } from "../layout/floorLayout";
import { beltColour, machineColour, TILE } from "./floorPalette";

export class Merger extends Container {
  constructor(readonly layout: MergerLayout) {
    super();
    const { rect } = layout;
    const size = rect.w * TILE;
    this.position.set(rect.x * TILE, rect.y * TILE);

    const housing = new Graphics();
    housing.roundRect(-4, -4, size + 8, size + 8, 5).fill(machineColour.edge);
    housing.roundRect(-1, -1, size + 2, size + 2, 4).fill(machineColour.plate);
    housing.rect(6, 6, size - 12, size - 12).fill(beltColour.moving.base);
    // Two inlets converging into one arrow pointing along the fed line.
    housing
      .moveTo(8, 9)
      .lineTo(size / 2, size / 2)
      .lineTo(8, size - 9)
      .stroke({ width: 3, color: machineColour.slotEdge, cap: "round", join: "round" });
    housing.poly([size / 2 - 2, size / 2 - 7, size - 7, size / 2, size / 2 - 2, size / 2 + 7]).fill(0xc7ced8);
    for (const [x, y] of [
      [0, 0],
      [size, 0],
      [0, size],
      [size, size],
    ] as const) {
      housing.circle(x, y, 2).fill(machineColour.slotEdge);
    }
    this.addChild(housing);
  }
}
