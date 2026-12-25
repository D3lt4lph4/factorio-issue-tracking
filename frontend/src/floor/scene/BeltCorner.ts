// A belt corner: the quarter turn where a feeder's row turns onto the belt collecting into a merger. Its slats sweep round the turn while the belt moves.
import { Container, Graphics } from "pixi.js";
import type { BeltJunctionLayout } from "../layout/feederLayout";
import { BELT_SPEED, RAIL_THICKNESS } from "./Belt";
import { beltColour, machineColour, TILE } from "./floorPalette";

/** Angle between two slats, measured on the turn's centre line. */
const SLAT_ANGLE = TILE / 4 / (TILE / 2);

export class BeltCorner extends Container {
  private readonly frame = new Graphics();
  private readonly slats = new Graphics();
  private readonly slatMask = new Graphics();
  private readonly rails = new Graphics();
  private moving = false;

  constructor(beltJunctionLayout: BeltJunctionLayout) {
    super();
    // Drawn as the turn from the west edge to the bottom edge, around the bottom-left corner; mirrored for a turn north.
    this.slats.position.set(0, TILE);
    this.slats.mask = this.slatMask;
    this.addChild(this.frame, this.slatMask, this.slats, this.rails);
    this.update(beltJunctionLayout);
  }

  update(beltJunctionLayout: BeltJunctionLayout): void {
    const colour = beltColour[beltJunctionLayout.state];
    this.moving = beltJunctionLayout.state === "moving";
    const { rect } = beltJunctionLayout;
    if (beltJunctionLayout.turn === "south") {
      this.position.set(rect.x * TILE, rect.y * TILE);
      this.scale.set(1, 1);
    } else {
      this.position.set(rect.x * TILE, (rect.y + rect.h) * TILE);
      this.scale.set(1, -1);
    }

    this.frame.clear();
    this.frame.rect(0, 0, TILE, TILE).fill(machineColour.edge);
    this.frame.moveTo(0, TILE).arc(0, TILE, TILE, -Math.PI / 2, 0).lineTo(0, TILE).fill(colour.surface);

    this.slatMask.clear().moveTo(0, TILE).arc(0, TILE, TILE - RAIL_THICKNESS, -Math.PI / 2, 0).lineTo(0, TILE).fill(0xffffff);
    this.slats.clear();
    for (let angle = 0; angle < Math.PI * 2; angle += SLAT_ANGLE) {
      const cos = Math.cos(angle);
      const sin = Math.sin(angle);
      this.slats.moveTo(cos * RAIL_THICKNESS * 1.6, sin * RAIL_THICKNESS * 1.6).lineTo(cos * TILE, sin * TILE);
    }
    this.slats.stroke({ width: 1.6, color: colour.seam });

    this.rails.clear();
    this.rails.arc(0, TILE, TILE - RAIL_THICKNESS / 2, -Math.PI / 2, 0).stroke({ width: RAIL_THICKNESS, color: colour.rail });
    this.rails.arc(0, TILE, TILE - 0.6, -Math.PI / 2, 0).stroke({ width: 1.2, color: colour.railLight });
    this.rails.moveTo(0, TILE).arc(0, TILE, RAIL_THICKNESS * 1.6, -Math.PI / 2, 0).lineTo(0, TILE).fill(colour.rail);
    this.rails.circle(2, TILE - 2, 2).fill(colour.railDark);
    // A curved arrow on the centre line, pointing round the turn.
    const radius = TILE / 2;
    const tipAngle = -Math.PI / 4 + 0.25;
    this.rails.arc(0, TILE, radius, -Math.PI / 2 + 0.35, tipAngle).stroke({ width: 2.4, color: colour.chevron, cap: "round" });
    const tip = { x: Math.cos(tipAngle) * radius, y: TILE + Math.sin(tipAngle) * radius };
    this.rails
      .moveTo(tip.x - 6, tip.y - 1)
      .lineTo(tip.x, tip.y)
      .lineTo(tip.x - 1, tip.y - 6)
      .stroke({ width: 2.4, color: colour.chevron, cap: "round", join: "round" });
  }

  advance(deltaMs: number): void {
    if (this.moving) {
      this.slats.rotation = (this.slats.rotation + (BELT_SPEED * TILE * deltaMs) / 1000 / (TILE / 2)) % SLAT_ANGLE;
    }
  }
}
