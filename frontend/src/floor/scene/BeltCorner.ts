// A belt corner: the quarter turn where a feeder's row turns onto the belt collecting into a merger. Its slats sweep round the turn while the belt moves.
import { Container, Graphics } from "pixi.js";
import { BeltState } from "../../api/servedList/BeltState";
import type { BeltJunctionLayout } from "../layout/feederLayout";
import type { Point } from "../layout/geometry";
import { Flow } from "../layout/line/Flow";
import { BELT_SPEED, RAIL_LIGHT_EDGE_THICKNESS, RAIL_THICKNESS, SLATS_PER_TILE } from "./Belt";
import { type BeltColours, beltColour, machineColour, maskColour, TILE } from "./floorPalette";
import { MILLISECONDS_PER_SECOND } from "./timeUnits";

const QUARTER_TURN_ANGLE: number = Math.PI / 2;

/** Angle between two slats, measured on the turn's centre line. */
const SLAT_ANGLE: number = TILE / SLATS_PER_TILE / (TILE / 2);
const SLAT_SEAM_THICKNESS: number = 1.6;

/** The rail on the inside of the turn is a quarter disc in the corner; this is its radius for a rail 1 thick. */
const INNER_RAIL_RADIUS_RATIO: number = 1.6;
/** The dark pin in the corner the belt turns around. */
const PIN_INSET_WIDTH: number = 2;
const PIN_RADIUS: number = 2;

/** A curved arrow on the centre line, pointing round the turn: it starts this far into the turn and ends this far past its middle. */
const ARROW_START_ANGLE: number = 0.35;
const ARROW_TIP_ANGLE_PAST_MIDDLE: number = 0.25;
const ARROW_THICKNESS: number = 2.4;
/** From the arrow's tip to the end of each of the two strokes of its head: far along one axis, near along the other. */
const ARROWHEAD_FAR_OFFSET: number = 6;
const ARROWHEAD_NEAR_OFFSET: number = 1;

export class BeltCorner extends Container {
  private readonly frame: Graphics = new Graphics();
  private readonly slats: Graphics = new Graphics();
  private readonly slatMask: Graphics = new Graphics();
  private readonly rails: Graphics = new Graphics();
  private moving: boolean = false;

  constructor(beltJunctionLayout: BeltJunctionLayout) {
    super();
    // Drawn as the turn from the west edge to the bottom edge, around the bottom-left corner; mirrored for a turn north.
    this.slats.position.set(0, TILE);
    this.slats.mask = this.slatMask;
    this.addChild(this.frame, this.slatMask, this.slats, this.rails);
    this.update(beltJunctionLayout);
  }

  update(beltJunctionLayout: BeltJunctionLayout): void {
    const beltColours: BeltColours = beltColour[beltJunctionLayout.state];
    this.moving = beltJunctionLayout.state === BeltState.Moving;
    this.placeForTurn(beltJunctionLayout);
    this.drawFrame(beltColours);
    this.drawSlats(beltColours);
    this.drawRails(beltColours);
    this.drawTurnArrow(beltColours);
  }

  private placeForTurn({ rect, turn }: BeltJunctionLayout): void {
    if (turn === Flow.South) {
      this.position.set(rect.x * TILE, rect.y * TILE);
      this.scale.set(1, 1);
    } else {
      this.position.set(rect.x * TILE, (rect.y + rect.h) * TILE);
      this.scale.set(1, -1);
    }
  }

  private drawFrame(beltColours: BeltColours): void {
    this.frame.clear();
    this.frame.rect(0, 0, TILE, TILE).fill(machineColour.edge);
    this.frame.moveTo(0, TILE).arc(0, TILE, TILE, -QUARTER_TURN_ANGLE, 0).lineTo(0, TILE).fill(beltColours.surface);
  }

  private drawSlats(beltColours: BeltColours): void {
    this.slatMask.clear().moveTo(0, TILE).arc(0, TILE, TILE - RAIL_THICKNESS, -QUARTER_TURN_ANGLE, 0).lineTo(0, TILE).fill(maskColour);
    this.slats.clear();
    for (let angle: number = 0; angle < Math.PI * 2; angle += SLAT_ANGLE) {
      const cos: number = Math.cos(angle);
      const sin: number = Math.sin(angle);
      this.slats.moveTo(cos * RAIL_THICKNESS * INNER_RAIL_RADIUS_RATIO, sin * RAIL_THICKNESS * INNER_RAIL_RADIUS_RATIO).lineTo(cos * TILE, sin * TILE);
    }
    this.slats.stroke({ width: SLAT_SEAM_THICKNESS, color: beltColours.seam });
  }

  private drawRails(beltColours: BeltColours): void {
    this.rails.clear();
    this.rails.arc(0, TILE, TILE - RAIL_THICKNESS / 2, -QUARTER_TURN_ANGLE, 0).stroke({ width: RAIL_THICKNESS, color: beltColours.rail });
    this.rails.arc(0, TILE, TILE - RAIL_LIGHT_EDGE_THICKNESS / 2, -QUARTER_TURN_ANGLE, 0).stroke({ width: RAIL_LIGHT_EDGE_THICKNESS, color: beltColours.railLight });
    this.rails.moveTo(0, TILE).arc(0, TILE, RAIL_THICKNESS * INNER_RAIL_RADIUS_RATIO, -QUARTER_TURN_ANGLE, 0).lineTo(0, TILE).fill(beltColours.rail);
    this.rails.circle(PIN_INSET_WIDTH, TILE - PIN_INSET_WIDTH, PIN_RADIUS).fill(beltColours.railDark);
  }

  private drawTurnArrow(beltColours: BeltColours): void {
    const radius: number = TILE / 2;
    const tipAngle: number = -QUARTER_TURN_ANGLE / 2 + ARROW_TIP_ANGLE_PAST_MIDDLE;
    this.rails.arc(0, TILE, radius, -QUARTER_TURN_ANGLE + ARROW_START_ANGLE, tipAngle).stroke({ width: ARROW_THICKNESS, color: beltColours.chevron, cap: "round" });
    const tip: Point = { x: Math.cos(tipAngle) * radius, y: TILE + Math.sin(tipAngle) * radius };
    this.rails
      .moveTo(tip.x - ARROWHEAD_FAR_OFFSET, tip.y - ARROWHEAD_NEAR_OFFSET)
      .lineTo(tip.x, tip.y)
      .lineTo(tip.x - ARROWHEAD_NEAR_OFFSET, tip.y - ARROWHEAD_FAR_OFFSET)
      .stroke({ width: ARROW_THICKNESS, color: beltColours.chevron, cap: "round", join: "round" });
  }

  advance(deltaMs: number): void {
    if (this.moving) {
      this.slats.rotation = (this.slats.rotation + (BELT_SPEED * TILE * deltaMs) / MILLISECONDS_PER_SECOND / (TILE / 2)) % SLAT_ANGLE;
    }
  }
}
