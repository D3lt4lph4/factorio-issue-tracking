// A straight belt: a rubber band of slats between two steel rails with roller ends, and a chevron pointing the way items go.
// A moving belt's slats run; a stopped belt stands still, tinted red, with a stop bar at the station it backs up into.
import { Container, Graphics, Rectangle, type Renderer, type Text, type Texture, TilingSprite } from "pixi.js";
import { BeltState } from "../../api/servedList/BeltState";
import { Flow } from "../layout/line/Flow";
import type { BeltLayout } from "../layout/line/lineLayout";
import { CENTRE_ANCHOR_SHARE } from "./centreAnchor";
import { floorText } from "./floorText";
import { type BeltColours, beltColour, hazardColour, TILE, textColour } from "./floorPalette";
import { MILLISECONDS_PER_SECOND } from "./timeUnits";

/** Tiles per second. */
export const BELT_SPEED: number = 0.7;
/** Height of a rail, in pixels of a tile. */
export const RAIL_THICKNESS: number = 6;
export const SLATS_PER_TILE: number = 4;

const TEXTURE_PIXELS_PER_WORLD_PIXEL: number = 3;
/** Between the seam behind a slat and the slat. */
const SLAT_GAP: number = 1;
const SEAM_THICKNESS: number = 1.5;

/** A rail has a light top edge and a dark lip towards the surface; the ends of the rollers show along it. */
export const RAIL_LIGHT_EDGE_THICKNESS: number = 1.2;
const RAIL_DARK_LIP_THICKNESS: number = 1.2;
const ROLLER_RADIUS: number = 1.4;

/** The chevron, in shares of a tile. */
const CHEVRON_BACK_X_SHARE: number = 0.36;
const CHEVRON_TIP_X_SHARE: number = 0.56;
const CHEVRON_TOP_Y_SHARE: number = 0.34;
const CHEVRON_TIP_Y_SHARE: number = 0.5;
const CHEVRON_BOTTOM_Y_SHARE: number = 0.66;
const CHEVRON_THICKNESS: number = 3.2;

const EDGE_COLOUR: number = 0x000000;
const EDGE_THICKNESS: number = 1;
const EDGE_OPACITY: number = 0.5;

const STOP_BAR_WIDTH: number = 4;
const STOP_BAR_GAP_AT_BELT_EDGE: number = 2;
const HAZARD_STRIPE_HEIGHT: number = 3;
/** From the top of one hazard stripe to the top of the next. */
const HAZARD_STRIPE_PITCH: number = 6;

const OVERFLOW_FONT_SIZE: number = 13;

export type BeltTextures = Record<BeltState, Texture>;

function drawSlats(g: Graphics, beltColours: BeltColours): void {
  const pitch: number = TILE / SLATS_PER_TILE;
  for (let slatIndex: number = 0; slatIndex < SLATS_PER_TILE; slatIndex += 1) {
    const x: number = slatIndex * pitch;
    g.rect(x + SLAT_GAP, RAIL_THICKNESS, pitch - (SLAT_GAP + SEAM_THICKNESS), TILE - 2 * RAIL_THICKNESS).fill(beltColours.slat);
    g.rect(x + pitch - SEAM_THICKNESS, RAIL_THICKNESS, SEAM_THICKNESS, TILE - 2 * RAIL_THICKNESS).fill(beltColours.seam);
  }
}

function drawRails(g: Graphics, beltColours: BeltColours): void {
  const pitch: number = TILE / SLATS_PER_TILE;
  for (const top of [0, TILE - RAIL_THICKNESS]) {
    g.rect(0, top, TILE, RAIL_THICKNESS).fill(beltColours.rail);
    g.rect(0, top, TILE, RAIL_LIGHT_EDGE_THICKNESS).fill(beltColours.railLight);
    g.rect(0, top === 0 ? RAIL_THICKNESS - RAIL_DARK_LIP_THICKNESS : top, TILE, RAIL_DARK_LIP_THICKNESS).fill(beltColours.railDark);
    for (let rollerIndex: number = 0; rollerIndex < SLATS_PER_TILE; rollerIndex += 1) {
      g.circle(rollerIndex * pitch + pitch / 2, top + RAIL_THICKNESS / 2, ROLLER_RADIUS).fill(beltColours.roller);
    }
  }
}

/** The chevron sits on the surface, so it travels with the slats. */
function drawChevron(g: Graphics, beltColours: BeltColours): void {
  g.moveTo(TILE * CHEVRON_BACK_X_SHARE, TILE * CHEVRON_TOP_Y_SHARE)
    .lineTo(TILE * CHEVRON_TIP_X_SHARE, TILE * CHEVRON_TIP_Y_SHARE)
    .lineTo(TILE * CHEVRON_BACK_X_SHARE, TILE * CHEVRON_BOTTOM_Y_SHARE)
    .stroke({ width: CHEVRON_THICKNESS, color: beltColours.chevron, cap: "round", join: "round" });
}

function beltTileTexture(renderer: Renderer, beltState: BeltState): Texture {
  const beltColours: BeltColours = beltColour[beltState];
  const g: Graphics = new Graphics();
  g.rect(0, 0, TILE, TILE).fill(beltColours.surface);
  drawSlats(g, beltColours);
  drawRails(g, beltColours);
  drawChevron(g, beltColours);
  const texture: Texture = renderer.generateTexture({ target: g, frame: new Rectangle(0, 0, TILE, TILE), resolution: TEXTURE_PIXELS_PER_WORLD_PIXEL });
  g.destroy();
  return texture;
}

/** One tile of belt surface, pointing east. Made once per scene and shared by all belts and junctions. */
export function createBeltTextures(renderer: Renderer): BeltTextures {
  return { moving: beltTileTexture(renderer, BeltState.Moving), stopped: beltTileTexture(renderer, BeltState.Stopped) };
}

export class Belt extends Container {
  private readonly surface: TilingSprite;
  private readonly edge: Graphics = new Graphics();
  private readonly stopBar: Graphics = new Graphics();
  private overflowText: Text | null = null;
  private moving: boolean = false;

  constructor(beltLayout: BeltLayout, private readonly beltTextures: BeltTextures) {
    super();
    this.surface = new TilingSprite({ texture: beltTextures.moving, width: TILE, height: TILE });
    this.addChild(this.surface, this.edge, this.stopBar);
    this.update(beltLayout);
  }

  update(beltLayout: BeltLayout): void {
    const { rect, flow, state }: BeltLayout = beltLayout;
    this.moving = state === BeltState.Moving;
    const length: number = (flow === Flow.East ? rect.w : rect.h) * TILE;
    this.laySurface(state, length);
    this.turnTowardsFlow(beltLayout);
    this.drawStopBar(beltLayout, length);
    this.writeOverflowCount(beltLayout);
  }

  private laySurface(state: BeltState, length: number): void {
    this.surface.texture = this.beltTextures[state];
    this.surface.width = length;
    this.surface.height = TILE;
    this.edge.clear().rect(0, 0, length, TILE).stroke({ width: EDGE_THICKNESS, color: EDGE_COLOUR, alpha: EDGE_OPACITY });
  }

  private turnTowardsFlow({ rect, flow }: BeltLayout): void {
    if (flow === Flow.East) {
      this.position.set(rect.x * TILE, rect.y * TILE);
      this.rotation = 0;
    } else if (flow === Flow.South) {
      this.position.set((rect.x + rect.w) * TILE, rect.y * TILE);
      this.rotation = Math.PI / 2;
    } else {
      this.position.set(rect.x * TILE, (rect.y + rect.h) * TILE);
      this.rotation = -Math.PI / 2;
    }
  }

  /** A stopped belt into a station: a hazard bar across its end, where the pile presses against the station. */
  private drawStopBar(beltLayout: BeltLayout, length: number): void {
    this.stopBar.clear();
    if (!this.moving && beltLayout.stepLabel !== null) {
      const x: number = length - STOP_BAR_WIDTH;
      this.stopBar.rect(x, STOP_BAR_GAP_AT_BELT_EDGE, STOP_BAR_WIDTH, TILE - 2 * STOP_BAR_GAP_AT_BELT_EDGE).fill(hazardColour.dark);
      for (let y: number = STOP_BAR_GAP_AT_BELT_EDGE; y < TILE - STOP_BAR_GAP_AT_BELT_EDGE; y += HAZARD_STRIPE_PITCH) {
        this.stopBar.rect(x, y, STOP_BAR_WIDTH, HAZARD_STRIPE_HEIGHT).fill(hazardColour.stripe);
      }
    }
  }

  private writeOverflowCount({ rect, overflow }: BeltLayout): void {
    if (overflow) {
      if (!this.overflowText) {
        this.overflowText = floorText({ size: OVERFLOW_FONT_SIZE, colour: textColour.strong, weight: "700" });
        this.overflowText.anchor.set(CENTRE_ANCHOR_SHARE);
        this.addChild(this.overflowText);
      }
      this.overflowText.visible = true;
      this.overflowText.text = `+${overflow.count}`;
      this.overflowText.position.set((overflow.at.x - rect.x) * TILE, (overflow.at.y - rect.y) * TILE);
    } else if (this.overflowText) {
      this.overflowText.visible = false;
    }
  }

  /** Advances the surface; does nothing on a stopped belt. */
  advance(deltaMs: number): void {
    if (this.moving) {
      this.surface.tilePosition.x = (this.surface.tilePosition.x + (BELT_SPEED * TILE * deltaMs) / MILLISECONDS_PER_SECOND) % TILE;
    }
  }
}
