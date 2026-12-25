// A merger: the housing where the belts of the lines feeding a line join onto that line's first belt; its diverter turns while that belt moves.
import { Container, Graphics } from "pixi.js";
import type { MergerLayout, Side } from "../layout/feederLayout";
import { RAIL_THICKNESS } from "./Belt";
import { beltColour, machineColour, TILE } from "./floorPalette";

const RIM_WIDTH = 6;
/** Radians per second. */
const DIVERTER_SPEED = 1.4;

function octagon(g: Graphics, { left, top, size, cutSize }: { left: number; top: number; size: number; cutSize: number }): Graphics {
  return g.poly([
    left + cutSize, top,
    left + size - cutSize, top,
    left + size, top + cutSize,
    left + size, top + size - cutSize,
    left + size - cutSize, top + size,
    left + cutSize, top + size,
    left, top + size - cutSize,
    left, top + cutSize,
  ]);
}

export class Merger extends Container {
  private readonly housing = new Graphics();
  private readonly diverter = new Graphics();
  private readonly cap = new Graphics();
  private moving = false;

  constructor(mergerLayout: MergerLayout) {
    super();
    this.addChild(this.housing, this.diverter, this.cap);
    this.update(mergerLayout);
  }

  update(mergerLayout: MergerLayout): void {
    const { rect } = mergerLayout;
    const size = rect.w * TILE;
    const colour = beltColour[mergerLayout.state];
    this.moving = mergerLayout.state === "moving";
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g = this.housing.clear();
    octagon(g, { left: -RIM_WIDTH + 3, top: -RIM_WIDTH + 4, size: size + 2 * RIM_WIDTH, cutSize: 9 }).fill({ color: machineColour.shadow, alpha: 0.45 });
    octagon(g, { left: -RIM_WIDTH, top: -RIM_WIDTH, size: size + 2 * RIM_WIDTH, cutSize: 9 }).fill(machineColour.edge);
    octagon(g, { left: -RIM_WIDTH + 2, top: -RIM_WIDTH + 2, size: size + 2 * RIM_WIDTH - 4, cutSize: 8 }).fill(machineColour.bodyDark);
    // Mouths: the inlets and, on the east, the outlet onto the fed line.
    const mouth = (side: Side | "east") => {
      const mouthWidth = TILE - 2 * RAIL_THICKNESS;
      switch (side) {
        case "north":
          g.rect(RAIL_THICKNESS, -RIM_WIDTH, mouthWidth, RIM_WIDTH + 4).fill(colour.surface);
          break;
        case "south":
          g.rect(RAIL_THICKNESS, size - 4, mouthWidth, RIM_WIDTH + 4).fill(colour.surface);
          break;
        case "west":
          g.rect(-RIM_WIDTH, RAIL_THICKNESS, RIM_WIDTH + 4, mouthWidth).fill(colour.surface);
          break;
        case "east":
          g.rect(size - 4, RAIL_THICKNESS, RIM_WIDTH + 4, mouthWidth).fill(colour.surface);
          break;
      }
    };
    for (const side of mergerLayout.inlets) {
      mouth(side);
    }
    mouth("east");
    g.circle(size / 2, size / 2, size / 2 - 3).fill(colour.surface).stroke({ width: 2, color: machineColour.slotEdge });
    for (const [x, y] of [
      [-RIM_WIDTH + 5, size / 2],
      [size + RIM_WIDTH - 5, size / 2],
    ] as const) {
      g.circle(x, y - 12, 1.5).fill(machineColour.bolt);
      g.circle(x, y + 12, 1.5).fill(machineColour.bolt);
    }

    // Three curved vanes sweeping items round to the outlet.
    const d = this.diverter.clear();
    this.diverter.position.set(size / 2, size / 2);
    const radius = size / 2 - 5;
    for (let vaneIndex = 0; vaneIndex < 3; vaneIndex += 1) {
      const angle = (vaneIndex * Math.PI * 2) / 3;
      d.moveTo(Math.cos(angle) * 4, Math.sin(angle) * 4)
        .quadraticCurveTo(
          Math.cos(angle + 0.5) * radius * 0.7,
          Math.sin(angle + 0.5) * radius * 0.7,
          Math.cos(angle + 0.9) * radius,
          Math.sin(angle + 0.9) * radius,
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
