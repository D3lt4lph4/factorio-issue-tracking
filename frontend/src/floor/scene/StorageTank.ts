// A line's storage drawn as a tank before its first belt: a steel cylinder with a sight glass whose fluid level is the count against the capacity
// (full and pale without a capacity), the count in large figures readable at both detail levels, an outlet pipe onto the belt that runs with fluid
// while the tank holds work, and an overflowing look (orange fluid spilling over the rim) beyond the capacity. The level eases to a new count.
import { Container, Graphics, type Text } from "pixi.js";
import type { StorageLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { hoverColour, mailColour, selectionColour, tankColour, textColour, TILE } from "./floorPalette";

/** Share of the gauge per second while the level moves to a new count. */
const LEVEL_SPEED = 0.6;
const GLASS_X = 12;
const GLASS_WIDTH = 24;
const GLASS_TOP = 22;
const GLASS_BOTTOM_GAP = 20;
const COUNT_SIZE = 38;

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
  private shownLevel = -1;
  private targetLevel = 0;
  layout!: StorageLayout;

  constructor(storageLayout: StorageLayout) {
    super();
    this.nameText = floorText({ size: 16, colour: textColour.strong, weight: "600" });
    this.nameText.anchor.set(0, 1);
    this.countText = floorText({ size: COUNT_SIZE, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(0.5);
    this.capacityText = floorText({ size: 13, colour: textColour.muted, weight: "600" });
    this.capacityText.anchor.set(0.5, 0);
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
    g.rect(width - 6, pipeY - 8, 26, 16).fill(body.shellDark);
    g.rect(width - 6, pipeY - 4, 24, 8).fill(stocked ? fluidColour : tankColour.glass);
    g.rect(width + 16, pipeY - 10, 5, 20).fill(tankColour.hoop);
    // Shadow, shell, the cylinder's light and shade, the top cap and the hoops.
    g.roundRect(5, 7, width, height, 16).fill({ color: 0x000000, alpha: 0.45 });
    g.roundRect(0, 0, width, height, 16).fill(body.shellDark);
    g.roundRect(3, 3, width - 6, height - 6, 13).fill(body.shell);
    g.rect(GLASS_X + GLASS_WIDTH + 6, 6, 5, height - 12).fill({ color: body.shellLight, alpha: 0.55 });
    g.rect(width - 14, 6, 8, height - 12).fill({ color: 0x000000, alpha: 0.18 });
    g.ellipse(width / 2, 10, width / 2 - 8, 5).fill(body.shellLight).stroke({ width: 1.5, color: body.shellDark });
    for (const y of [height * 0.3, height * 0.74]) {
      g.rect(3, y, width - 6, 3).fill(tankColour.hoop);
      g.rect(3, y + 3, width - 6, 1).fill({ color: 0xffffff, alpha: 0.08 });
    }
    if (storageLayout.byEmail) {
      const left = width - 44;
      g.roundRect(left, 20, 30, 20, 2).fill(mailColour.envelope);
      g.moveTo(left, 21).lineTo(left + 15, 32).lineTo(left + 30, 21).stroke({ width: 1.6, color: mailColour.shellDark });
      g.rect(width - 3, 14, 3, 30).fill(mailColour.flag);
      g.rect(width - 3, 14, 13, 9).fill(mailColour.flag);
    }
    // The sight glass, behind the fluid.
    const glassHeight = height - GLASS_TOP - GLASS_BOTTOM_GAP;
    g.roundRect(GLASS_X - 3, GLASS_TOP - 3, GLASS_WIDTH + 6, glassHeight + 6, 5).fill(tankColour.hoop);
    g.roundRect(GLASS_X, GLASS_TOP, GLASS_WIDTH, glassHeight, 3).fill(tankColour.glass);

    // Ticks at quarters when there is a capacity to measure against; a reflection on the glass.
    const front = this.glassFront.clear();
    if (storage.capacity !== null) {
      for (const share of [0.25, 0.5, 0.75]) {
        const y = GLASS_TOP + glassHeight * (1 - share);
        front.rect(GLASS_X, y - 0.6, share === 0.5 ? GLASS_WIDTH : GLASS_WIDTH * 0.45, 1.2).fill({ color: tankColour.tick, alpha: 0.55 });
      }
    }
    front.rect(GLASS_X + 3, GLASS_TOP + 3, 3, glassHeight - 6).fill({ color: 0xffffff, alpha: 0.12 });

    // Spilling over the rim when overflowing.
    const spill = this.spill.clear();
    if (overflowing) {
      spill.ellipse(width / 2, 10, width / 2 - 12, 3.5).fill(tankColour.overflow);
      for (const [x, length] of [
        [width * 0.3, 22],
        [width * 0.55, 34],
        [width * 0.78, 16],
      ] as const) {
        spill.roundRect(x - 2.5, 10, 5, length, 2.5).fill(tankColour.overflow);
        spill.circle(x, 10 + length, 3.6).fill(tankColour.overflow);
      }
      spill.roundRect(-2, -2, width + 4, height + 4, 17).stroke({ width: 3, color: tankColour.overflow });
    }

    const textX = (GLASS_X + GLASS_WIDTH + width) / 2 + 2;
    this.countText.style.fill = overflowing ? tankColour.overflowLight : textColour.strong;
    this.countText.position.set(textX, height * 0.5);
    this.capacityText.position.set(textX, height * 0.5 + COUNT_SIZE / 2 + 1);
    this.writeCount();

    this.nameText.text = storage.name;
    this.nameText.position.set(1, storageLayout.nameBelow ? height + 22 : -4);

    this.outline.clear().roundRect(-7, -7, width + 14, height + 14, 18).stroke({ width: 3, color: selectionColour });
    this.hoverOutline.clear().roundRect(-6, -6, width + 12, height + 12, 18).stroke({ width: 2, color: hoverColour, alpha: 0.75 });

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
    const alpha = storage.capacity === null ? 0.45 : 1;
    const colour = storage.overflowing ? tankColour.overflow : tankColour.fluid;
    const lightColour = storage.overflowing ? tankColour.overflowLight : tankColour.fluidLight;
    const fluidHeight = (glassHeight - 2) * level;
    const top = GLASS_TOP + glassHeight - 1 - fluidHeight;
    g.roundRect(GLASS_X + 1, top, GLASS_WIDTH - 2, fluidHeight, 2).fill({ color: colour, alpha });
    g.rect(GLASS_X + 1, top, GLASS_WIDTH - 2, 2).fill({ color: lightColour, alpha });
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
    const roomWidth = rect.w * TILE - GLASS_X - GLASS_WIDTH - 14;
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
    this.nameText.scale.set(1 + simplifiedShare * 0.9);
    this.capacityText.scale.set(1 + simplifiedShare * 0.7);
  }

  /** Eases the level towards the count: the tank fills and drains. */
  animate(deltaMs: number): void {
    if (this.shownLevel === this.targetLevel) {
      return;
    }
    const step = (LEVEL_SPEED * deltaMs) / 1000;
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
