// A line's storage drawn as a tank before its first belt: a steel cylinder with a sight glass whose fluid level is the count against the capacity
// (full and pale without a capacity), the count in large figures readable at both detail levels, an outlet pipe onto the belt that runs with fluid
// while the tank holds work, and an overflowing look (orange fluid spilling over the rim) beyond the capacity. The level eases to a new count.
import { Container, Graphics, type Text } from "pixi.js";
import type { StorageLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { hoverColour, mailColour, selectionColour, tankColour, textColour, TILE } from "./floorPalette";

/** Share of the gauge per second while the level moves to a new count. */
const LEVEL_SPEED = 0.6;
const MILLISECONDS_PER_SECOND = 1000;
/** Below every real level: the tank has not been drawn yet, so its first level is shown at once instead of eased to. */
const LEVEL_BEFORE_FIRST_DRAWING = -1;

const PIPE_LENGTH = 26;
const PIPE_WIDTH = 16;
/** How far the pipe and its fluid reach under the shell. */
const PIPE_OVERLAP_LENGTH = 6;
const PIPE_FLUID_LENGTH = 24;
const PIPE_FLUID_WIDTH = 8;
const PIPE_FLANGE_OFFSET_X = 16;
const PIPE_FLANGE_THICKNESS = 5;
const PIPE_FLANGE_WIDTH = 20;

const SHADOW_OFFSET_X = 5;
const SHADOW_OFFSET_Y = 7;
const SHADOW_COLOUR = 0x000000;
const SHADOW_OPACITY = 0.45;

const SHELL_CORNER_RADIUS = 16;
const SHELL_EDGE_THICKNESS = 3;
const SHELL_INNER_CORNER_RADIUS = 13;

/** The cylinder's light and shade are two upright stripes that stop this far from the top and the bottom of the shell. */
const STRIPE_INSET_HEIGHT = 6;
const LIGHT_STRIPE_GAP_AFTER_GLASS = 6;
const LIGHT_STRIPE_WIDTH = 5;
const LIGHT_STRIPE_OPACITY = 0.55;
const SHADE_STRIPE_OFFSET_FROM_RIGHT = 14;
const SHADE_STRIPE_WIDTH = 8;
const SHADE_STRIPE_COLOUR = 0x000000;
const SHADE_STRIPE_OPACITY = 0.18;

const CAP_CENTRE_Y = 10;
const CAP_INSET_WIDTH = 8;
const CAP_RADIUS_Y = 5;
const CAP_EDGE_THICKNESS = 1.5;

const HOOP_POSITION_SHARES = [0.3, 0.74];
const HOOP_THICKNESS = 3;
const HOOP_LIGHT_THICKNESS = 1;
const HOOP_LIGHT_COLOUR = 0xffffff;
const HOOP_LIGHT_OPACITY = 0.08;

const ENVELOPE_OFFSET_FROM_RIGHT = 44;
const ENVELOPE_TOP = 20;
const ENVELOPE_WIDTH = 30;
const ENVELOPE_HEIGHT = 20;
const ENVELOPE_CORNER_RADIUS = 2;
const ENVELOPE_FLAP_TOP = 21;
const ENVELOPE_FLAP_POINT_Y = 32;
const ENVELOPE_FLAP_LINE_THICKNESS = 1.6;
const FLAG_TOP = 14;
const FLAG_POLE_WIDTH = 3;
const FLAG_POLE_HEIGHT = 30;
const FLAG_WIDTH = 13;
const FLAG_HEIGHT = 9;

const GLASS_X = 12;
const GLASS_WIDTH = 24;
const GLASS_TOP = 22;
const GLASS_BOTTOM_GAP = 20;
const GLASS_CORNER_RADIUS = 3;
const GLASS_FRAME_THICKNESS = 3;
const GLASS_FRAME_CORNER_RADIUS = 5;

const HALF_FULL_LEVEL = 0.5;
const TICK_LEVELS = [0.25, HALF_FULL_LEVEL, 0.75];
/** The half full tick crosses the whole glass; the others only this share of its width. */
const SHORT_TICK_WIDTH_SHARE = 0.45;
const TICK_THICKNESS = 1.2;
const TICK_OPACITY = 0.55;

const REFLECTION_INSET_WIDTH = 3;
const REFLECTION_WIDTH = 3;
const REFLECTION_COLOUR = 0xffffff;
const REFLECTION_OPACITY = 0.12;

const FLUID_INSET_WIDTH = 1;
const FLUID_CORNER_RADIUS = 2;
const FLUID_SURFACE_THICKNESS = 2;
const PALE_FLUID_OPACITY = 0.45;

const OVERFLOW_POOL_INSET_WIDTH = 12;
const OVERFLOW_POOL_RADIUS_Y = 3.5;
const OVERFLOW_DRIPS = [
  { positionShare: 0.3, length: 22 },
  { positionShare: 0.55, length: 34 },
  { positionShare: 0.78, length: 16 },
];
const OVERFLOW_DRIP_WIDTH = 5;
const OVERFLOW_DROP_RADIUS = 3.6;
const OVERFLOW_OUTLINE = { gap: 2, cornerRadius: 17, thickness: 3 };

/** A text anchored here is centred on its position. */
const CENTRE_ANCHOR_SHARE = 0.5;
/** Moves the count and the capacity right of the middle of the room beside the glass. */
const TEXT_OFFSET_X = 2;
const COUNT_SIZE = 38;
const COUNT_POSITION_SHARE = 0.5;
/** The room kept free beside the count, both sides together. */
const COUNT_SIDE_GAPS_WIDTH = 14;
const CAPACITY_FONT_SIZE = 13;
const CAPACITY_GAP_BELOW_COUNT = 1;
/** How much the text has grown once fully zoomed out, as a share of its size. */
const CAPACITY_GROWTH_SHARE = 0.7;

const NAME_FONT_SIZE = 16;
const NAME_OFFSET_X = 1;
const NAME_GAP_ABOVE_TANK = 4;
/** From the bottom of the tank to the bottom of the name, when the name is below. */
const NAME_OFFSET_BELOW_TANK = 22;
/** How much the text has grown once fully zoomed out, as a share of its size. */
const NAME_GROWTH_SHARE = 0.9;

const SELECTION_OUTLINE = { gap: 7, cornerRadius: 18, thickness: 3 };
const HOVER_OUTLINE = { gap: 6, cornerRadius: 18, thickness: 2, opacity: 0.75 };

/** The fill shown in the gauge, 0 to 1. */
function levelOf(storageLayout: StorageLayout): number {
  const { work_item_count: workItemCount, capacity } = storageLayout.storage;
  if (capacity === null) {
    return workItemCount > 0 ? 1 : 0;
  }
  return Math.min(1, workItemCount / capacity);
}

export class StorageTank extends Container {
  private readonly shell = new Graphics();
  private readonly fluid = new Graphics();
  private readonly glassFront = new Graphics();
  private readonly spill = new Graphics();
  private readonly nameText: Text;
  private readonly countText: Text;
  private readonly capacityText: Text;
  private matchedCount: number | null = null;
  private readonly outline = new Graphics();
  private readonly hoverOutline = new Graphics();
  private shownLevel = LEVEL_BEFORE_FIRST_DRAWING;
  private targetLevel = 0;
  layout!: StorageLayout;

  constructor(storageLayout: StorageLayout) {
    super();
    this.nameText = floorText({ size: NAME_FONT_SIZE, colour: textColour.strong, weight: "600" });
    this.nameText.anchor.set(0, 1);
    this.countText = floorText({ size: COUNT_SIZE, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(CENTRE_ANCHOR_SHARE);
    this.capacityText = floorText({ size: CAPACITY_FONT_SIZE, colour: textColour.muted, weight: "600" });
    this.capacityText.anchor.set(CENTRE_ANCHOR_SHARE, 0);
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.shell, this.fluid, this.glassFront, this.spill, this.nameText, this.countText, this.capacityText, this.hoverOutline, this.outline);
    this.update(storageLayout);
  }

  update(storageLayout: StorageLayout): void {
    this.layout = storageLayout;
    const { rect, storage } = storageLayout;
    const width = rect.w * TILE;
    const height = rect.h * TILE;
    const stocked = storage.work_item_count > 0;
    const overflowing = storage.overflowing;
    const fluidColour = overflowing ? tankColour.overflow : tankColour.fluid;
    // The storage of a line of e-mail requests is a mailbox: blue, with an envelope and a raised flag.
    const body = storageLayout.byEmail ? mailColour : tankColour;
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g = this.shell.clear();
    // The outlet pipe onto the first belt, running with fluid while the tank holds work.
    const pipeY = height / 2;
    g.rect(width - PIPE_OVERLAP_LENGTH, pipeY - PIPE_WIDTH / 2, PIPE_LENGTH, PIPE_WIDTH).fill(body.shellDark);
    g.rect(width - PIPE_OVERLAP_LENGTH, pipeY - PIPE_FLUID_WIDTH / 2, PIPE_FLUID_LENGTH, PIPE_FLUID_WIDTH).fill(
      stocked ? fluidColour : tankColour.glass,
    );
    g.rect(width + PIPE_FLANGE_OFFSET_X, pipeY - PIPE_FLANGE_WIDTH / 2, PIPE_FLANGE_THICKNESS, PIPE_FLANGE_WIDTH).fill(tankColour.hoop);
    g.roundRect(SHADOW_OFFSET_X, SHADOW_OFFSET_Y, width, height, SHELL_CORNER_RADIUS).fill({ color: SHADOW_COLOUR, alpha: SHADOW_OPACITY });
    g.roundRect(0, 0, width, height, SHELL_CORNER_RADIUS).fill(body.shellDark);
    g.roundRect(
      SHELL_EDGE_THICKNESS,
      SHELL_EDGE_THICKNESS,
      width - 2 * SHELL_EDGE_THICKNESS,
      height - 2 * SHELL_EDGE_THICKNESS,
      SHELL_INNER_CORNER_RADIUS,
    ).fill(body.shell);
    g.rect(GLASS_X + GLASS_WIDTH + LIGHT_STRIPE_GAP_AFTER_GLASS, STRIPE_INSET_HEIGHT, LIGHT_STRIPE_WIDTH, height - 2 * STRIPE_INSET_HEIGHT).fill({
      color: body.shellLight,
      alpha: LIGHT_STRIPE_OPACITY,
    });
    g.rect(width - SHADE_STRIPE_OFFSET_FROM_RIGHT, STRIPE_INSET_HEIGHT, SHADE_STRIPE_WIDTH, height - 2 * STRIPE_INSET_HEIGHT).fill({
      color: SHADE_STRIPE_COLOUR,
      alpha: SHADE_STRIPE_OPACITY,
    });
    g.ellipse(width / 2, CAP_CENTRE_Y, width / 2 - CAP_INSET_WIDTH, CAP_RADIUS_Y)
      .fill(body.shellLight)
      .stroke({ width: CAP_EDGE_THICKNESS, color: body.shellDark });
    for (const positionShare of HOOP_POSITION_SHARES) {
      const y = height * positionShare;
      g.rect(SHELL_EDGE_THICKNESS, y, width - 2 * SHELL_EDGE_THICKNESS, HOOP_THICKNESS).fill(tankColour.hoop);
      g.rect(SHELL_EDGE_THICKNESS, y + HOOP_THICKNESS, width - 2 * SHELL_EDGE_THICKNESS, HOOP_LIGHT_THICKNESS).fill({
        color: HOOP_LIGHT_COLOUR,
        alpha: HOOP_LIGHT_OPACITY,
      });
    }
    if (storageLayout.byEmail) {
      const left = width - ENVELOPE_OFFSET_FROM_RIGHT;
      g.roundRect(left, ENVELOPE_TOP, ENVELOPE_WIDTH, ENVELOPE_HEIGHT, ENVELOPE_CORNER_RADIUS).fill(mailColour.envelope);
      g.moveTo(left, ENVELOPE_FLAP_TOP)
        .lineTo(left + ENVELOPE_WIDTH / 2, ENVELOPE_FLAP_POINT_Y)
        .lineTo(left + ENVELOPE_WIDTH, ENVELOPE_FLAP_TOP)
        .stroke({ width: ENVELOPE_FLAP_LINE_THICKNESS, color: mailColour.shellDark });
      g.rect(width - FLAG_POLE_WIDTH, FLAG_TOP, FLAG_POLE_WIDTH, FLAG_POLE_HEIGHT).fill(mailColour.flag);
      g.rect(width - FLAG_POLE_WIDTH, FLAG_TOP, FLAG_WIDTH, FLAG_HEIGHT).fill(mailColour.flag);
    }
    // The sight glass, behind the fluid.
    const glassHeight = height - GLASS_TOP - GLASS_BOTTOM_GAP;
    g.roundRect(
      GLASS_X - GLASS_FRAME_THICKNESS,
      GLASS_TOP - GLASS_FRAME_THICKNESS,
      GLASS_WIDTH + 2 * GLASS_FRAME_THICKNESS,
      glassHeight + 2 * GLASS_FRAME_THICKNESS,
      GLASS_FRAME_CORNER_RADIUS,
    ).fill(tankColour.hoop);
    g.roundRect(GLASS_X, GLASS_TOP, GLASS_WIDTH, glassHeight, GLASS_CORNER_RADIUS).fill(tankColour.glass);

    // Ticks only when there is a capacity to measure against.
    const front = this.glassFront.clear();
    if (storage.capacity !== null) {
      for (const tickLevel of TICK_LEVELS) {
        const y = GLASS_TOP + glassHeight * (1 - tickLevel);
        front
          .rect(GLASS_X, y - TICK_THICKNESS / 2, tickLevel === HALF_FULL_LEVEL ? GLASS_WIDTH : GLASS_WIDTH * SHORT_TICK_WIDTH_SHARE, TICK_THICKNESS)
          .fill({ color: tankColour.tick, alpha: TICK_OPACITY });
      }
    }
    front
      .rect(GLASS_X + REFLECTION_INSET_WIDTH, GLASS_TOP + REFLECTION_INSET_WIDTH, REFLECTION_WIDTH, glassHeight - 2 * REFLECTION_INSET_WIDTH)
      .fill({ color: REFLECTION_COLOUR, alpha: REFLECTION_OPACITY });

    // Spilling over the rim when overflowing.
    const spill = this.spill.clear();
    if (overflowing) {
      spill.ellipse(width / 2, CAP_CENTRE_Y, width / 2 - OVERFLOW_POOL_INSET_WIDTH, OVERFLOW_POOL_RADIUS_Y).fill(tankColour.overflow);
      for (const { positionShare, length } of OVERFLOW_DRIPS) {
        const x = width * positionShare;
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

    const textX = (GLASS_X + GLASS_WIDTH + width) / 2 + TEXT_OFFSET_X;
    this.countText.style.fill = overflowing ? tankColour.overflowLight : textColour.strong;
    this.countText.position.set(textX, height * COUNT_POSITION_SHARE);
    this.capacityText.position.set(textX, height * COUNT_POSITION_SHARE + COUNT_SIZE / 2 + CAPACITY_GAP_BELOW_COUNT);
    this.writeCount();

    this.nameText.text = storage.name;
    this.nameText.position.set(NAME_OFFSET_X, storageLayout.nameBelow ? height + NAME_OFFSET_BELOW_TANK : -NAME_GAP_ABOVE_TANK);

    this.outline
      .clear()
      .roundRect(
        -SELECTION_OUTLINE.gap,
        -SELECTION_OUTLINE.gap,
        width + 2 * SELECTION_OUTLINE.gap,
        height + 2 * SELECTION_OUTLINE.gap,
        SELECTION_OUTLINE.cornerRadius,
      )
      .stroke({ width: SELECTION_OUTLINE.thickness, color: selectionColour });
    this.hoverOutline
      .clear()
      .roundRect(-HOVER_OUTLINE.gap, -HOVER_OUTLINE.gap, width + 2 * HOVER_OUTLINE.gap, height + 2 * HOVER_OUTLINE.gap, HOVER_OUTLINE.cornerRadius)
      .stroke({ width: HOVER_OUTLINE.thickness, color: hoverColour, alpha: HOVER_OUTLINE.opacity });

    this.targetLevel = levelOf(storageLayout);
    if (this.shownLevel < 0) {
      this.shownLevel = this.targetLevel;
    }
    this.drawFluid();
  }

  private drawFluid(): void {
    const { storage, rect } = this.layout;
    const height = rect.h * TILE;
    const glassHeight = height - GLASS_TOP - GLASS_BOTTOM_GAP;
    const g = this.fluid.clear();
    const level = this.shownLevel;
    if (level <= 0) {
      return;
    }
    // Without a capacity the level says nothing: the fluid is shown pale.
    const alpha = storage.capacity === null ? PALE_FLUID_OPACITY : 1;
    const colour = storage.overflowing ? tankColour.overflow : tankColour.fluid;
    const lightColour = storage.overflowing ? tankColour.overflowLight : tankColour.fluidLight;
    const fluidHeight = (glassHeight - 2 * FLUID_INSET_WIDTH) * level;
    const top = GLASS_TOP + glassHeight - FLUID_INSET_WIDTH - fluidHeight;
    g.roundRect(GLASS_X + FLUID_INSET_WIDTH, top, GLASS_WIDTH - 2 * FLUID_INSET_WIDTH, fluidHeight, FLUID_CORNER_RADIUS).fill({ color: colour, alpha });
    g.rect(GLASS_X + FLUID_INSET_WIDTH, top, GLASS_WIDTH - 2 * FLUID_INSET_WIDTH, FLUID_SURFACE_THICKNESS).fill({ color: lightColour, alpha });
  }

  /** How many stored items match the active filters; null when no filter is on. The tank then counts them, "of" all it holds; the gauge stays the total. */
  setMatched(matchedCount: number | null): void {
    this.matchedCount = matchedCount;
    this.writeCount();
  }

  private writeCount(): void {
    const { rect, storage } = this.layout;
    this.countText.text = String(this.matchedCount ?? storage.work_item_count);
    this.countText.scale.set(1);
    const roomWidth = rect.w * TILE - GLASS_X - GLASS_WIDTH - COUNT_SIDE_GAPS_WIDTH;
    if (this.countText.width > roomWidth) {
      this.countText.scale.set(roomWidth / this.countText.width);
    }
    const ofCount = this.matchedCount !== null ? storage.work_item_count : storage.capacity;
    this.capacityText.visible = ofCount !== null;
    this.capacityText.text = ofCount !== null ? `of ${ofCount}` : "";
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }

  setHovered(hovered: boolean): void {
    this.hoverOutline.visible = hovered;
  }

  /** `level` is the floor's detail level (1 detailed, 0 simplified): zoomed out, the name and the capacity grow to stay readable, like a station block's. */
  setDetail(level: number): void {
    const simplifiedShare = 1 - level;
    this.nameText.scale.set(1 + simplifiedShare * NAME_GROWTH_SHARE);
    this.capacityText.scale.set(1 + simplifiedShare * CAPACITY_GROWTH_SHARE);
  }

  /** Eases the level towards the count: the tank fills and drains. */
  animate(deltaMs: number): void {
    if (this.shownLevel === this.targetLevel) {
      return;
    }
    const step = (LEVEL_SPEED * deltaMs) / MILLISECONDS_PER_SECOND;
    const levelDifference = this.targetLevel - this.shownLevel;
    this.shownLevel = Math.abs(levelDifference) <= step ? this.targetLevel : this.shownLevel + Math.sign(levelDifference) * step;
    this.drawFluid();
  }

  /** At the count's level at once, for reduced motion. */
  rest(): void {
    this.shownLevel = this.targetLevel;
    this.drawFluid();
  }
}
