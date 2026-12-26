// A merger: the housing where the belts of the lines feeding a line join onto that line's first belt; its diverter turns while that belt moves.
import { Container, Graphics } from "pixi.js";
import { BeltState } from "../../api/servedList/BeltState";
import type { MergerLayout } from "../layout/feederLayout";
import { Side } from "../layout/Side";
import { RAIL_THICKNESS } from "./Belt";
import { FLOOR_SHADOW_OPACITY } from "./castShadow";
import { type BeltColours, beltColour, machineColour, shadowColour, TILE } from "./floorPalette";
import { MILLISECONDS_PER_SECOND } from "./timeUnits";

const RIM_WIDTH: number = 6;

const SHADOW_OFFSET_X: number = 3;
const SHADOW_OFFSET_Y: number = 4;

/** How much of each corner is cut off to make an octagon: of the housing, and of the plate on it. */
const HOUSING_CUT_SIZE: number = 9;
const PLATE_INSET_WIDTH: number = 2;
const PLATE_CUT_SIZE: number = 8;

/** How far a mouth reaches past the rim, over the merger's own tile. */
const MOUTH_REACH_INSIDE_RIM: number = 4;

/** The round well in the housing where the diverter turns. */
const WELL_GAP_INSIDE_TILE: number = 3;
const WELL_EDGE_THICKNESS: number = 2;

const BOLT_INSET_WIDTH: number = 5;
const BOLT_OFFSET_FROM_MIDDLE_Y: number = 12;
const BOLT_RADIUS: number = 1.5;

/** Three curved vanes sweep the items round to the outlet; each starts near the centre and bends as it goes out. */
const VANE_COUNT: number = 3;
const VANE_START_RADIUS: number = 4;
const VANE_BEND_ANGLE: number = 0.5;
const VANE_BEND_RADIUS_SHARE: number = 0.7;
const VANE_END_ANGLE: number = 0.9;
const VANE_GAP_INSIDE_TILE: number = 5;
const VANE_THICKNESS: number = 3;

const CAP_RADIUS: number = 4.5;
const CAP_EDGE_THICKNESS: number = 1.5;

/** The arrow showing the way out, east. */
const ARROW_BACK_INSET_WIDTH: number = 9;
const ARROW_TIP_INSET_WIDTH: number = 3;
const ARROW_HALF_HEIGHT: number = 5;

/** Radians per second. */
const DIVERTER_SPEED: number = 1.4;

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

/** What a merger is drawn by: its side in pixels and the colours of the belt it feeds. */
interface MergerShape {
  size: number;
  colour: BeltColours;
}

function drawHousing(g: Graphics, size: number): void {
  octagon(g, { left: -RIM_WIDTH + SHADOW_OFFSET_X, top: -RIM_WIDTH + SHADOW_OFFSET_Y, size: size + 2 * RIM_WIDTH, cutSize: HOUSING_CUT_SIZE }).fill({
    color: shadowColour,
    alpha: FLOOR_SHADOW_OPACITY,
  });
  octagon(g, { left: -RIM_WIDTH, top: -RIM_WIDTH, size: size + 2 * RIM_WIDTH, cutSize: HOUSING_CUT_SIZE }).fill(machineColour.edge);
  octagon(g, {
    left: -RIM_WIDTH + PLATE_INSET_WIDTH,
    top: -RIM_WIDTH + PLATE_INSET_WIDTH,
    size: size + 2 * RIM_WIDTH - 2 * PLATE_INSET_WIDTH,
    cutSize: PLATE_CUT_SIZE,
  }).fill(machineColour.bodyDark);
}

function drawMouth(g: Graphics, side: Side, { size, colour }: MergerShape): void {
  const mouthWidth: number = TILE - 2 * RAIL_THICKNESS;
  switch (side) {
    case Side.North:
      g.rect(RAIL_THICKNESS, -RIM_WIDTH, mouthWidth, RIM_WIDTH + MOUTH_REACH_INSIDE_RIM).fill(colour.surface);
      break;
    case Side.South:
      g.rect(RAIL_THICKNESS, size - MOUTH_REACH_INSIDE_RIM, mouthWidth, RIM_WIDTH + MOUTH_REACH_INSIDE_RIM).fill(colour.surface);
      break;
    case Side.West:
      g.rect(-RIM_WIDTH, RAIL_THICKNESS, RIM_WIDTH + MOUTH_REACH_INSIDE_RIM, mouthWidth).fill(colour.surface);
      break;
    case Side.East:
      g.rect(size - MOUTH_REACH_INSIDE_RIM, RAIL_THICKNESS, RIM_WIDTH + MOUTH_REACH_INSIDE_RIM, mouthWidth).fill(colour.surface);
      break;
  }
}

/** The inlets and, on the east, the outlet onto the fed line. */
function drawMouths(g: Graphics, inlets: Side[], mergerShape: MergerShape): void {
  for (const side of inlets) {
    drawMouth(g, side, mergerShape);
  }
  drawMouth(g, Side.East, mergerShape);
}

function drawWell(g: Graphics, { size, colour }: MergerShape): void {
  g.circle(size / 2, size / 2, size / 2 - WELL_GAP_INSIDE_TILE).fill(colour.surface).stroke({ width: WELL_EDGE_THICKNESS, color: machineColour.slotEdge });
}

function drawBolts(g: Graphics, size: number): void {
  for (const [x, y] of [
    [-RIM_WIDTH + BOLT_INSET_WIDTH, size / 2],
    [size + RIM_WIDTH - BOLT_INSET_WIDTH, size / 2],
  ] as const) {
    g.circle(x, y - BOLT_OFFSET_FROM_MIDDLE_Y, BOLT_RADIUS).fill(machineColour.bolt);
    g.circle(x, y + BOLT_OFFSET_FROM_MIDDLE_Y, BOLT_RADIUS).fill(machineColour.bolt);
  }
}

function drawVanes(d: Graphics, { size, colour }: MergerShape): void {
  const radius: number = size / 2 - VANE_GAP_INSIDE_TILE;
  for (let vaneIndex: number = 0; vaneIndex < VANE_COUNT; vaneIndex += 1) {
    const angle: number = (vaneIndex * Math.PI * 2) / VANE_COUNT;
    d.moveTo(Math.cos(angle) * VANE_START_RADIUS, Math.sin(angle) * VANE_START_RADIUS)
      .quadraticCurveTo(
        Math.cos(angle + VANE_BEND_ANGLE) * radius * VANE_BEND_RADIUS_SHARE,
        Math.sin(angle + VANE_BEND_ANGLE) * radius * VANE_BEND_RADIUS_SHARE,
        Math.cos(angle + VANE_END_ANGLE) * radius,
        Math.sin(angle + VANE_END_ANGLE) * radius,
      )
      .stroke({ width: VANE_THICKNESS, color: colour.rail, cap: "round" });
  }
}

/** The cap over the diverter's axis and the arrow showing the way out. */
function drawCap(g: Graphics, { size, colour }: MergerShape): void {
  g.circle(size / 2, size / 2, CAP_RADIUS).fill(colour.railLight).stroke({ width: CAP_EDGE_THICKNESS, color: machineColour.edge });
  g.poly([
    size - ARROW_BACK_INSET_WIDTH, size / 2 - ARROW_HALF_HEIGHT,
    size - ARROW_TIP_INSET_WIDTH, size / 2,
    size - ARROW_BACK_INSET_WIDTH, size / 2 + ARROW_HALF_HEIGHT,
  ]).fill(colour.railLight);
}

export class Merger extends Container {
  private readonly housing: Graphics = new Graphics();
  private readonly diverter: Graphics = new Graphics();
  private readonly cap: Graphics = new Graphics();
  private moving: boolean = false;

  constructor(mergerLayout: MergerLayout) {
    super();
    this.addChild(this.housing, this.diverter, this.cap);
    this.update(mergerLayout);
  }

  update(mergerLayout: MergerLayout): void {
    const { rect }: MergerLayout = mergerLayout;
    const size: number = rect.w * TILE;
    const colour: BeltColours = beltColour[mergerLayout.state];
    this.moving = mergerLayout.state === BeltState.Moving;
    this.position.set(rect.x * TILE, rect.y * TILE);
    this.drawStill(mergerLayout.inlets, { size, colour });
    this.drawDiverter({ size, colour });
    drawCap(this.cap.clear(), { size, colour });
  }

  /** What does not turn: the housing with its mouths, its well and its bolts. */
  private drawStill(inlets: Side[], mergerShape: MergerShape): void {
    const g: Graphics = this.housing.clear();
    drawHousing(g, mergerShape.size);
    drawMouths(g, inlets, mergerShape);
    drawWell(g, mergerShape);
    drawBolts(g, mergerShape.size);
  }

  private drawDiverter(mergerShape: MergerShape): void {
    const d: Graphics = this.diverter.clear();
    this.diverter.position.set(mergerShape.size / 2, mergerShape.size / 2);
    drawVanes(d, mergerShape);
  }

  advance(deltaMs: number): void {
    if (this.moving) {
      this.diverter.rotation = (this.diverter.rotation + (DIVERTER_SPEED * deltaMs) / MILLISECONDS_PER_SECOND) % (Math.PI * 2);
    }
  }
}
