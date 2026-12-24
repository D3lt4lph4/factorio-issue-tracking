// A merger: the housing where the belts of the lines feeding a line join onto that line's first belt; its diverter turns while that belt moves.
import { Container, Graphics } from "pixi.js";
import type { MergerLayout, Side } from "../layout/feederLayout";
import { RAIL } from "./Belt";
import { beltColour, machineColour, TILE } from "./floorPalette";

const RIM = 6;
/** Radians per second. */
const DIVERTER_SPEED = 1.4;

function octagon(g: Graphics, left: number, top: number, size: number, cut: number): Graphics {
  return g.poly([
    left + cut, top,
    left + size - cut, top,
    left + size, top + cut,
    left + size, top + size - cut,
    left + size - cut, top + size,
    left + cut, top + size,
    left, top + size - cut,
    left, top + cut,
  ]);
}

export class Merger extends Container {
  private readonly housing = new Graphics();
  private readonly diverter = new Graphics();
  private readonly cap = new Graphics();
  private moving = false;
  layout!: MergerLayout;

  constructor(layout: MergerLayout) {
    super();
    this.addChild(this.housing, this.diverter, this.cap);
    this.update(layout);
  }

  update(layout: MergerLayout): void {
    this.layout = layout;
    const { rect } = layout;
    const size = rect.w * TILE;
    const colour = beltColour[layout.state];
    this.moving = layout.state === "moving";
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g = this.housing.clear();
    octagon(g, -RIM + 3, -RIM + 4, size + 2 * RIM, 9).fill({ color: machineColour.shadow, alpha: 0.45 });
    octagon(g, -RIM, -RIM, size + 2 * RIM, 9).fill(machineColour.edge);
    octagon(g, -RIM + 2, -RIM + 2, size + 2 * RIM - 4, 8).fill(machineColour.bodyDark);
    // Mouths: the inlets and, on the east, the outlet onto the fed line.
    const mouth = (side: Side | "east") => {
      const w = TILE - 2 * RAIL;
      switch (side) {
        case "north":
          g.rect(RAIL, -RIM, w, RIM + 4).fill(colour.surface);
          break;
        case "south":
          g.rect(RAIL, size - 4, w, RIM + 4).fill(colour.surface);
          break;
        case "west":
          g.rect(-RIM, RAIL, RIM + 4, w).fill(colour.surface);
          break;
        case "east":
          g.rect(size - 4, RAIL, RIM + 4, w).fill(colour.surface);
          break;
      }
    };
    for (const side of layout.inlets) {
      mouth(side);
    }
    mouth("east");
    g.circle(size / 2, size / 2, size / 2 - 3).fill(colour.surface).stroke({ width: 2, color: machineColour.slotEdge });
    for (const [x, y] of [
      [-RIM + 5, size / 2],
      [size + RIM - 5, size / 2],
    ] as const) {
      g.circle(x, y - 12, 1.5).fill(machineColour.bolt);
      g.circle(x, y + 12, 1.5).fill(machineColour.bolt);
    }

    // Three curved vanes sweeping items round to the outlet.
    const d = this.diverter.clear();
    this.diverter.position.set(size / 2, size / 2);
    const r = size / 2 - 5;
    for (let vane = 0; vane < 3; vane += 1) {
      const angle = (vane * Math.PI * 2) / 3;
      d.moveTo(Math.cos(angle) * 4, Math.sin(angle) * 4)
        .quadraticCurveTo(
          Math.cos(angle + 0.5) * r * 0.7,
          Math.sin(angle + 0.5) * r * 0.7,
          Math.cos(angle + 0.9) * r,
          Math.sin(angle + 0.9) * r,
        )
        .stroke({ width: 3, color: colour.rail, cap: "round" });
    }
    this.cap.clear().circle(size / 2, size / 2, 4.5).fill(colour.railLight).stroke({ width: 1.5, color: machineColour.edge });
    // The way out, east.
    this.cap
      .poly([size - 9, size / 2 - 5, size - 3, size / 2, size - 9, size / 2 + 5])
      .fill(colour.railLight);
  }

  advance(deltaMs: number): void {
    if (this.moving) {
      this.diverter.rotation = (this.diverter.rotation + (DIVERTER_SPEED * deltaMs) / 1000) % (Math.PI * 2);
    }
  }
}
