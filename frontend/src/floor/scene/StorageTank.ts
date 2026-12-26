// A line's storage drawn as a tank before its first belt: a steel cylinder with a sight glass whose fluid level is the count against the capacity
// (full and pale without a capacity), the count in large figures readable at both detail levels, an outlet pipe onto the belt that runs with fluid
// while the tank holds work, and an overflowing look (orange fluid spilling over the rim) beyond the capacity. The level eases to a new count.
import { Container, Graphics, type Text } from "pixi.js";
import type { StorageFloor } from "../../api/generated/StorageFloor";
import type { ColumnLayout, StorageLayout } from "../layout/line/lineLayout";
import { castTallShadow } from "./castShadow";
import { CENTRE_ANCHOR_SHARE } from "./centreAnchor";
import { fitName } from "./fitName";
import { floorText } from "./floorText";
import { type ShellColours, highlightColour, mailColour, shadeColour, tankColour, textColour, TILE } from "./floorPalette";
import { GAP_BESIDE_COLUMN_EDGE, GAP_UNDER_NAME, NAME_OFFSET_X, nameText } from "./nameText";
import { outlineBox } from "./outlines";
import { shrinkToWidth } from "./shrinkToWidth";
import { MILLISECONDS_PER_SECOND } from "./timeUnits";

/** Share of the gauge per second while the level moves to a new count. */
const LEVEL_SPEED: number = 0.6;
/** Below every real level: the tank has not been drawn yet, so its first level is shown at once instead of eased to. */
const LEVEL_BEFORE_FIRST_DRAWING: number = -1;

const PIPE_LENGTH: number = 26;
const PIPE_WIDTH: number = 16;
/** How far the pipe and its fluid reach under the shell. */
const PIPE_OVERLAP_LENGTH: number = 6;
const PIPE_FLUID_LENGTH: number = 24;
const PIPE_FLUID_WIDTH: number = 8;
const PIPE_FLANGE_OFFSET_X: number = 16;
const PIPE_FLANGE_THICKNESS: number = 5;
const PIPE_FLANGE_WIDTH: number = 20;

const SHELL_CORNER_RADIUS: number = 16;
const SHELL_EDGE_THICKNESS: number = 3;
const SHELL_INNER_CORNER_RADIUS: number = 13;

/** The cylinder's light and shade are two upright stripes that stop this far from the top and the bottom of the shell. */
const STRIPE_INSET_HEIGHT: number = 6;
const LIGHT_STRIPE_GAP_AFTER_GLASS: number = 6;
const LIGHT_STRIPE_WIDTH: number = 5;
const LIGHT_STRIPE_OPACITY: number = 0.55;
const SHADE_STRIPE_OFFSET_FROM_RIGHT: number = 14;
const SHADE_STRIPE_WIDTH: number = 8;
const SHADE_STRIPE_OPACITY: number = 0.18;

const CAP_CENTRE_Y: number = 10;
const CAP_INSET_WIDTH: number = 8;
const CAP_RADIUS_Y: number = 5;
const CAP_EDGE_THICKNESS: number = 1.5;

const HOOP_POSITION_SHARES: number[] = [0.3, 0.74];
const HOOP_THICKNESS: number = 3;
const HOOP_LIGHT_THICKNESS: number = 1;
const HOOP_LIGHT_OPACITY: number = 0.08;

const ENVELOPE_OFFSET_FROM_RIGHT: number = 44;
const ENVELOPE_TOP: number = 20;
const ENVELOPE_WIDTH: number = 30;
const ENVELOPE_HEIGHT: number = 20;
const ENVELOPE_CORNER_RADIUS: number = 2;
const ENVELOPE_FLAP_TOP: number = 21;
const ENVELOPE_FLAP_POINT_Y: number = 32;
const ENVELOPE_FLAP_LINE_THICKNESS: number = 1.6;
const FLAG_TOP: number = 14;
const FLAG_POLE_WIDTH: number = 3;
const FLAG_POLE_HEIGHT: number = 30;
const FLAG_WIDTH: number = 13;
const FLAG_HEIGHT: number = 9;

const GLASS_X: number = 12;
const GLASS_WIDTH: number = 24;
const GLASS_TOP: number = 22;
const GLASS_BOTTOM_GAP: number = 20;
const GLASS_CORNER_RADIUS: number = 3;
const GLASS_FRAME_THICKNESS: number = 3;
const GLASS_FRAME_CORNER_RADIUS: number = 5;

const HALF_FULL_LEVEL: number = 0.5;
const TICK_LEVELS: number[] = [0.25, HALF_FULL_LEVEL, 0.75];
/** The half full tick crosses the whole glass; the others only this share of its width. */
const SHORT_TICK_WIDTH_SHARE: number = 0.45;
const TICK_THICKNESS: number = 1.2;
const TICK_OPACITY: number = 0.55;

const REFLECTION_INSET_WIDTH: number = 3;
const REFLECTION_WIDTH: number = 3;
const REFLECTION_COLOUR: number = 0xffffff;
const REFLECTION_OPACITY: number = 0.12;

const FLUID_INSET_WIDTH: number = 1;
const FLUID_CORNER_RADIUS: number = 2;
const FLUID_SURFACE_THICKNESS: number = 2;
const PALE_FLUID_OPACITY: number = 0.45;

const OVERFLOW_POOL_INSET_WIDTH: number = 12;
const OVERFLOW_POOL_RADIUS_Y: number = 3.5;
interface OverflowDrip {
  /** From the left of the tank, as a share of its width. */
  positionShare: number;
  length: number;
}

const OVERFLOW_DRIPS: OverflowDrip[] = [
  { positionShare: 0.3, length: 22 },
  { positionShare: 0.55, length: 34 },
  { positionShare: 0.78, length: 16 },
];
const OVERFLOW_DRIP_WIDTH: number = 5;
const OVERFLOW_DROP_RADIUS: number = 3.6;
const OVERFLOW_OUTLINE: Record<"gap" | "cornerRadius" | "thickness", number> = { gap: 2, cornerRadius: 17, thickness: 3 };

/** Moves the count and the capacity right of the middle of the room beside the glass. */
const TEXT_OFFSET_X: number = 2;
const COUNT_FONT_SIZE: number = 38;
const COUNT_POSITION_SHARE: number = 0.5;
/** The room kept free beside the count, both sides together. */
const COUNT_SIDE_GAPS_WIDTH: number = 14;
const CAPACITY_FONT_SIZE: number = 13;
const CAPACITY_GAP_BELOW_COUNT: number = 1;
/** How much the text has grown once fully zoomed out, as a share of its size. */
const CAPACITY_GROWTH_SHARE: number = 0.7;

/** From the bottom of the tank to the bottom of the name, when the name is below. */
const NAME_OFFSET_BELOW_TANK: number = 22;
/** How much the text has grown once fully zoomed out, as a share of its size. */
const NAME_GROWTH_SHARE: number = 0.9;

const OUTLINE_CORNER_RADIUS: number = 18;

/** The fill shown in the gauge, 0 to 1. */
function levelOf(storageLayout: StorageLayout): number {
  const { work_item_count: workItemCount, capacity }: StorageFloor = storageLayout.storageFloor;
  if (capacity === null) {
    return workItemCount > 0 ? 1 : 0;
  }
  return Math.min(1, workItemCount / capacity);
}

/** The size of a tank in pixels, and the colours of its shell. */
interface TankShell {
  width: number;
  height: number;
  shellColours: ShellColours;
}

/** The outlet pipe onto the first belt, running with fluid while the tank holds work. */
function drawOutletPipe(g: Graphics, { width, height, shellColours, pipeFluidColour }: TankShell & { pipeFluidColour: number }): void {
  const pipeY: number = height / 2;
  g.rect(width - PIPE_OVERLAP_LENGTH, pipeY - PIPE_WIDTH / 2, PIPE_LENGTH, PIPE_WIDTH).fill(shellColours.shellDark);
  g.rect(width - PIPE_OVERLAP_LENGTH, pipeY - PIPE_FLUID_WIDTH / 2, PIPE_FLUID_LENGTH, PIPE_FLUID_WIDTH).fill(pipeFluidColour);
  g.rect(width + PIPE_FLANGE_OFFSET_X, pipeY - PIPE_FLANGE_WIDTH / 2, PIPE_FLANGE_THICKNESS, PIPE_FLANGE_WIDTH).fill(tankColour.hoop);
}

function drawCylinder(g: Graphics, { width, height, shellColours }: TankShell): void {
  castTallShadow(g, { width, height, cornerRadius: SHELL_CORNER_RADIUS });
  g.roundRect(0, 0, width, height, SHELL_CORNER_RADIUS).fill(shellColours.shellDark);
  g.roundRect(
    SHELL_EDGE_THICKNESS,
    SHELL_EDGE_THICKNESS,
    width - 2 * SHELL_EDGE_THICKNESS,
    height - 2 * SHELL_EDGE_THICKNESS,
    SHELL_INNER_CORNER_RADIUS,
  ).fill(shellColours.shell);
}

function drawStripes(g: Graphics, { width, height, shellColours }: TankShell): void {
  g.rect(GLASS_X + GLASS_WIDTH + LIGHT_STRIPE_GAP_AFTER_GLASS, STRIPE_INSET_HEIGHT, LIGHT_STRIPE_WIDTH, height - 2 * STRIPE_INSET_HEIGHT).fill({
    color: shellColours.shellLight,
    alpha: LIGHT_STRIPE_OPACITY,
  });
  g.rect(width - SHADE_STRIPE_OFFSET_FROM_RIGHT, STRIPE_INSET_HEIGHT, SHADE_STRIPE_WIDTH, height - 2 * STRIPE_INSET_HEIGHT).fill({
    color: shadeColour,
    alpha: SHADE_STRIPE_OPACITY,
  });
}

function drawCap(g: Graphics, { width, shellColours }: TankShell): void {
  g.ellipse(width / 2, CAP_CENTRE_Y, width / 2 - CAP_INSET_WIDTH, CAP_RADIUS_Y)
    .fill(shellColours.shellLight)
    .stroke({ width: CAP_EDGE_THICKNESS, color: shellColours.shellDark });
}

function drawHoops(g: Graphics, { width, height }: TankShell): void {
  for (const positionShare of HOOP_POSITION_SHARES) {
    const y: number = height * positionShare;
    g.rect(SHELL_EDGE_THICKNESS, y, width - 2 * SHELL_EDGE_THICKNESS, HOOP_THICKNESS).fill(tankColour.hoop);
    g.rect(SHELL_EDGE_THICKNESS, y + HOOP_THICKNESS, width - 2 * SHELL_EDGE_THICKNESS, HOOP_LIGHT_THICKNESS).fill({
      color: highlightColour,
      alpha: HOOP_LIGHT_OPACITY,
    });
  }
}

/** The envelope and raised flag of a mailbox. */
function drawEnvelopeAndFlag(g: Graphics, width: number): void {
  const left: number = width - ENVELOPE_OFFSET_FROM_RIGHT;
  g.roundRect(left, ENVELOPE_TOP, ENVELOPE_WIDTH, ENVELOPE_HEIGHT, ENVELOPE_CORNER_RADIUS).fill(mailColour.envelope);
  g.moveTo(left, ENVELOPE_FLAP_TOP)
    .lineTo(left + ENVELOPE_WIDTH / 2, ENVELOPE_FLAP_POINT_Y)
    .lineTo(left + ENVELOPE_WIDTH, ENVELOPE_FLAP_TOP)
    .stroke({ width: ENVELOPE_FLAP_LINE_THICKNESS, color: mailColour.shellDark });
  g.rect(width - FLAG_POLE_WIDTH, FLAG_TOP, FLAG_POLE_WIDTH, FLAG_POLE_HEIGHT).fill(mailColour.flag);
  g.rect(width - FLAG_POLE_WIDTH, FLAG_TOP, FLAG_WIDTH, FLAG_HEIGHT).fill(mailColour.flag);
}

function glassHeightIn(tankHeight: number): number {
  return tankHeight - GLASS_TOP - GLASS_BOTTOM_GAP;
}

/** The sight glass, behind the fluid. */
function drawSightGlass(g: Graphics, tankHeight: number): void {
  const glassHeight: number = glassHeightIn(tankHeight);
  g.roundRect(
    GLASS_X - GLASS_FRAME_THICKNESS,
    GLASS_TOP - GLASS_FRAME_THICKNESS,
    GLASS_WIDTH + 2 * GLASS_FRAME_THICKNESS,
    glassHeight + 2 * GLASS_FRAME_THICKNESS,
    GLASS_FRAME_CORNER_RADIUS,
  ).fill(tankColour.hoop);
  g.roundRect(GLASS_X, GLASS_TOP, GLASS_WIDTH, glassHeight, GLASS_CORNER_RADIUS).fill(tankColour.glass);
}

function drawTicks(front: Graphics, tankHeight: number): void {
  for (const tickLevel of TICK_LEVELS) {
    const y: number = GLASS_TOP + glassHeightIn(tankHeight) * (1 - tickLevel);
    front
      .rect(GLASS_X, y - TICK_THICKNESS / 2, tickLevel === HALF_FULL_LEVEL ? GLASS_WIDTH : GLASS_WIDTH * SHORT_TICK_WIDTH_SHARE, TICK_THICKNESS)
      .fill({ color: tankColour.tick, alpha: TICK_OPACITY });
  }
}

function drawReflection(front: Graphics, tankHeight: number): void {
  front
    .rect(GLASS_X + REFLECTION_INSET_WIDTH, GLASS_TOP + REFLECTION_INSET_WIDTH, REFLECTION_WIDTH, glassHeightIn(tankHeight) - 2 * REFLECTION_INSET_WIDTH)
    .fill({ color: REFLECTION_COLOUR, alpha: REFLECTION_OPACITY });
}

/** Fluid spilling over the rim of an overflowing tank. */
function drawOverflow(spill: Graphics, { width, height }: { width: number; height: number }): void {
  spill.ellipse(width / 2, CAP_CENTRE_Y, width / 2 - OVERFLOW_POOL_INSET_WIDTH, OVERFLOW_POOL_RADIUS_Y).fill(tankColour.overflow);
  for (const { positionShare, length } of OVERFLOW_DRIPS) {
    const x: number = width * positionShare;
    spill.roundRect(x - OVERFLOW_DRIP_WIDTH / 2, CAP_CENTRE_Y, OVERFLOW_DRIP_WIDTH, length, OVERFLOW_DRIP_WIDTH / 2).fill(tankColour.overflow);
    spill.circle(x, CAP_CENTRE_Y + length, OVERFLOW_DROP_RADIUS).fill(tankColour.overflow);
  }
  spill
    .roundRect(
      -OVERFLOW_OUTLINE.gap,
      -OVERFLOW_OUTLINE.gap,
      width + 2 * OVERFLOW_OUTLINE.gap,
      height + 2 * OVERFLOW_OUTLINE.gap,
      OVERFLOW_OUTLINE.cornerRadius,
    )
    .stroke({ width: OVERFLOW_OUTLINE.thickness, color: tankColour.overflow });
}

export class StorageTank extends Container {
  private readonly shell: Graphics = new Graphics();
  private readonly fluid: Graphics = new Graphics();
  private readonly glassFront: Graphics = new Graphics();
  private readonly spill: Graphics = new Graphics();
  private readonly nameText: Text;
  private readonly countText: Text;
  private readonly capacityText: Text;
  private matchedWorkItemCount: number | null = null;
  private readonly outline: Graphics = new Graphics();
  private readonly hoverOutline: Graphics = new Graphics();
  private shownLevel: number = LEVEL_BEFORE_FIRST_DRAWING;
  private targetLevel: number = 0;
  /** On a column, up to the edge of the room the column takes; without a limit on a row. */
  private nameRoomWidth: number = Number.POSITIVE_INFINITY;
  /** The detail level of the floor: 1 detailed, 0 simplified. */
  private detailLevel: number = 1;
  layout!: StorageLayout;

  /** `columnLayout` is that of the line of the storage; null when the line is a row. */
  constructor(storageLayout: StorageLayout, columnLayout: ColumnLayout | null) {
    super();
    this.nameText = nameText();
    this.countText = floorText({ size: COUNT_FONT_SIZE, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(CENTRE_ANCHOR_SHARE);
    this.capacityText = floorText({ size: CAPACITY_FONT_SIZE, colour: textColour.muted, weight: "600" });
    this.capacityText.anchor.set(CENTRE_ANCHOR_SHARE, 0);
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.shell, this.fluid, this.glassFront, this.spill, this.nameText, this.countText, this.capacityText, this.hoverOutline, this.outline);
    this.update(storageLayout, columnLayout);
  }

  update(storageLayout: StorageLayout, columnLayout: ColumnLayout | null): void {
    this.layout = storageLayout;
    const { rect }: StorageLayout = storageLayout;
    const width: number = rect.w * TILE;
    const height: number = rect.h * TILE;
    this.position.set(rect.x * TILE, rect.y * TILE);

    this.drawShell(storageLayout);
    this.drawGlassFront(storageLayout);
    this.drawSpill(storageLayout);
    this.placeCount(storageLayout);
    this.placeName(storageLayout, columnLayout);
    outlineBox({ selectionOutline: this.outline, hoverOutline: this.hoverOutline }, { width, height, cornerRadius: OUTLINE_CORNER_RADIUS });
    this.fillToLevel(storageLayout);
  }

  /** The tank behind its fluid; the storage of a line of e-mail requests is a mailbox: blue, with an envelope and a raised flag. */
  private drawShell({ rect, storageFloor, byEmail }: StorageLayout): void {
    const shellColours: ShellColours = byEmail ? mailColour : tankColour;
    const tankShell: TankShell = { width: rect.w * TILE, height: rect.h * TILE, shellColours };
    const fluidColour: number = storageFloor.is_overflowing ? tankColour.overflow : tankColour.fluid;
    const g: Graphics = this.shell.clear();
    drawOutletPipe(g, { ...tankShell, pipeFluidColour: storageFloor.work_item_count > 0 ? fluidColour : tankColour.glass });
    drawCylinder(g, tankShell);
    drawStripes(g, tankShell);
    drawCap(g, tankShell);
    drawHoops(g, tankShell);
    if (byEmail) {
      drawEnvelopeAndFlag(g, tankShell.width);
    }
    drawSightGlass(g, tankShell.height);
  }

  /** What lies over the fluid; ticks only when there is a capacity to measure against. */
  private drawGlassFront({ rect, storageFloor }: StorageLayout): void {
    const front: Graphics = this.glassFront.clear();
    if (storageFloor.capacity !== null) {
      drawTicks(front, rect.h * TILE);
    }
    drawReflection(front, rect.h * TILE);
  }

  private drawSpill({ rect, storageFloor }: StorageLayout): void {
    const spill: Graphics = this.spill.clear();
    if (storageFloor.is_overflowing) {
      drawOverflow(spill, { width: rect.w * TILE, height: rect.h * TILE });
    }
  }

  private placeCount({ rect, storageFloor }: StorageLayout): void {
    const textX: number = (GLASS_X + GLASS_WIDTH + rect.w * TILE) / 2 + TEXT_OFFSET_X;
    const countY: number = rect.h * TILE * COUNT_POSITION_SHARE;
    this.countText.style.fill = storageFloor.is_overflowing ? tankColour.overflowLight : textColour.strong;
    this.countText.position.set(textX, countY);
    this.capacityText.position.set(textX, countY + COUNT_FONT_SIZE / 2 + CAPACITY_GAP_BELOW_COUNT);
    this.writeCount();
  }

  private placeName({ rect, nameBelow }: StorageLayout, columnLayout: ColumnLayout | null): void {
    this.nameRoomWidth = columnLayout ? (columnLayout.right - rect.x) * TILE - NAME_OFFSET_X - GAP_BESIDE_COLUMN_EDGE : Number.POSITIVE_INFINITY;
    this.writeName();
    this.nameText.position.set(NAME_OFFSET_X, nameBelow ? rect.h * TILE + NAME_OFFSET_BELOW_TANK : -GAP_UNDER_NAME);
  }

  /** The level eases to a new count; the first one is shown at once. */
  private fillToLevel(storageLayout: StorageLayout): void {
    this.targetLevel = levelOf(storageLayout);
    if (this.shownLevel < 0) {
      this.shownLevel = this.targetLevel;
    }
    this.drawFluid();
  }

  private drawFluid(): void {
    const { storageFloor, rect }: StorageLayout = this.layout;
    const height: number = rect.h * TILE;
    const glassHeight: number = glassHeightIn(height);
    const g: Graphics = this.fluid.clear();
    const level: number = this.shownLevel;
    if (level <= 0) {
      return;
    }
    // Without a capacity the level says nothing: the fluid is shown pale.
    const alpha: number = storageFloor.capacity === null ? PALE_FLUID_OPACITY : 1;
    const colour: number = storageFloor.is_overflowing ? tankColour.overflow : tankColour.fluid;
    const lightColour: number = storageFloor.is_overflowing ? tankColour.overflowLight : tankColour.fluidLight;
    const fluidHeight: number = (glassHeight - 2 * FLUID_INSET_WIDTH) * level;
    const top: number = GLASS_TOP + glassHeight - FLUID_INSET_WIDTH - fluidHeight;
    g.roundRect(GLASS_X + FLUID_INSET_WIDTH, top, GLASS_WIDTH - 2 * FLUID_INSET_WIDTH, fluidHeight, FLUID_CORNER_RADIUS).fill({ color: colour, alpha });
    g.rect(GLASS_X + FLUID_INSET_WIDTH, top, GLASS_WIDTH - 2 * FLUID_INSET_WIDTH, FLUID_SURFACE_THICKNESS).fill({ color: lightColour, alpha });
  }

  /** How many stored items match the active filters; null when no filter is on. The tank then counts them, "of" all it holds; the gauge stays the total. */
  setMatchedWorkItemCount(matchedWorkItemCount: number | null): void {
    this.matchedWorkItemCount = matchedWorkItemCount;
    this.writeCount();
  }

  private writeCount(): void {
    const { rect, storageFloor }: StorageLayout = this.layout;
    this.countText.text = String(this.matchedWorkItemCount ?? storageFloor.work_item_count);
    shrinkToWidth(this.countText, rect.w * TILE - GLASS_X - GLASS_WIDTH - COUNT_SIDE_GAPS_WIDTH);
    const outOfWorkItemCount: number | null = this.matchedWorkItemCount !== null ? storageFloor.work_item_count : storageFloor.capacity;
    this.capacityText.visible = outOfWorkItemCount !== null;
    this.capacityText.text = outOfWorkItemCount !== null ? `of ${outOfWorkItemCount}` : "";
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }

  setHovered(hovered: boolean): void {
    this.hoverOutline.visible = hovered;
  }

  /** Zoomed out, the name and the capacity grow to stay readable, like a station block's, as far as the name has room. */
  setDetail(detailLevel: number): void {
    if (detailLevel === this.detailLevel) {
      return;
    }
    this.detailLevel = detailLevel;
    this.writeName();
    this.capacityText.scale.set(1 + (1 - detailLevel) * CAPACITY_GROWTH_SHARE);
  }

  private writeName(): void {
    fitName({ nameText: this.nameText, name: this.layout.storageFloor.name, roomWidth: this.nameRoomWidth, fullScale: 1 + (1 - this.detailLevel) * NAME_GROWTH_SHARE });
  }

  /** Eases the level towards the count: the tank fills and drains. */
  animate(deltaMs: number): void {
    if (this.shownLevel === this.targetLevel) {
      return;
    }
    const levelStep: number = (LEVEL_SPEED * deltaMs) / MILLISECONDS_PER_SECOND;
    const levelDifference: number = this.targetLevel - this.shownLevel;
    this.shownLevel = Math.abs(levelDifference) <= levelStep ? this.targetLevel : this.shownLevel + Math.sign(levelDifference) * levelStep;
    this.drawFluid();
  }

  /** At the count's level at once, for reduced motion. */
  rest(): void {
    this.shownLevel = this.targetLevel;
    this.drawFluid();
  }
}
