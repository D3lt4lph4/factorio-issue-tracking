// A straight belt: a rubber band of slats between two steel rails with roller ends, and a chevron pointing the way items go.
// A moving belt's slats run; a stopped belt stands still, tinted red, with a stop bar at the station it backs up into.
import { Container, Graphics, Rectangle, type Renderer, type Text, type Texture, TilingSprite } from "pixi.js";
import type { BeltState } from "../../api/generated/BeltState";
import type { BeltLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { beltColour, hazardColour, TILE, textColour } from "./floorPalette";

/** Tiles per second. */
export const BELT_SPEED = 0.7;
/** Height of a rail, in pixels of a tile. */
export const RAIL_THICKNESS = 6;
const SLATS_PER_TILE = 4;

export type BeltTextures = Record<BeltState, Texture>;

/** One tile of belt surface, pointing east. Made once per scene and shared by all belts and junctions. */
export function createBeltTextures(renderer: Renderer): BeltTextures {
  const make = (beltState: BeltState): Texture => {
    const colour = beltColour[beltState];
    const g = new Graphics();
    g.rect(0, 0, TILE, TILE).fill(colour.surface);
    const pitch = TILE / SLATS_PER_TILE;
    for (let slatIndex = 0; slatIndex < SLATS_PER_TILE; slatIndex += 1) {
      const x = slatIndex * pitch;
      g.rect(x + 1, RAIL_THICKNESS, pitch - 2.5, TILE - 2 * RAIL_THICKNESS).fill(colour.slat);
      g.rect(x + pitch - 1.5, RAIL_THICKNESS, 1.5, TILE - 2 * RAIL_THICKNESS).fill(colour.seam);
    }
    // Rails with a light top edge and a dark lip towards the surface; roller ends along them.
    for (const top of [0, TILE - RAIL_THICKNESS]) {
      g.rect(0, top, TILE, RAIL_THICKNESS).fill(colour.rail);
      g.rect(0, top, TILE, 1.2).fill(colour.railLight);
      g.rect(0, top === 0 ? RAIL_THICKNESS - 1.2 : top, TILE, 1.2).fill(colour.railDark);
      for (let rollerIndex = 0; rollerIndex < SLATS_PER_TILE; rollerIndex += 1) {
        g.circle(rollerIndex * pitch + pitch / 2, top + RAIL_THICKNESS / 2, 1.4).fill(colour.roller);
      }
    }
    // The chevron sits on the surface, so it travels with the slats.
    g.moveTo(TILE * 0.36, TILE * 0.34)
      .lineTo(TILE * 0.56, TILE * 0.5)
      .lineTo(TILE * 0.36, TILE * 0.66)
      .stroke({ width: 3.2, color: colour.chevron, cap: "round", join: "round" });
    const texture = renderer.generateTexture({ target: g, frame: new Rectangle(0, 0, TILE, TILE), resolution: 3 });
    g.destroy();
    return texture;
  };
  return { moving: make("moving"), stopped: make("stopped") };
}

export class Belt extends Container {
  private readonly surface: TilingSprite;
  private readonly edge = new Graphics();
  private readonly stopBar = new Graphics();
  private overflowText: Text | null = null;
  private moving = false;

  constructor(beltLayout: BeltLayout, private readonly beltTextures: BeltTextures) {
    super();
    this.surface = new TilingSprite({ texture: beltTextures.moving, width: TILE, height: TILE });
    this.addChild(this.surface, this.edge, this.stopBar);
    this.update(beltLayout);
  }

  update(beltLayout: BeltLayout): void {
    const { rect, flow, state } = beltLayout;
    this.moving = state === "moving";
    const length = (flow === "east" ? rect.w : rect.h) * TILE;
    this.surface.texture = this.beltTextures[state];
    this.surface.width = length;
    this.surface.height = TILE;
    this.edge.clear().rect(0, 0, length, TILE).stroke({ width: 1, color: 0x000000, alpha: 0.5 });

    if (flow === "east") {
      this.position.set(rect.x * TILE, rect.y * TILE);
      this.rotation = 0;
    } else if (flow === "south") {
      this.position.set((rect.x + rect.w) * TILE, rect.y * TILE);
      this.rotation = Math.PI / 2;
    } else {
      this.position.set(rect.x * TILE, (rect.y + rect.h) * TILE);
      this.rotation = -Math.PI / 2;
    }

    // A stopped belt into a station: hazard bar across its end, where the pile presses against the station.
    this.stopBar.clear();
    if (!this.moving && beltLayout.stepLabel !== null) {
      const x = length - 4;
      this.stopBar.rect(x, 2, 4, TILE - 4).fill(hazardColour.dark);
      for (let y = 2; y < TILE - 2; y += 6) {
        this.stopBar.rect(x, y, 4, 3).fill(hazardColour.stripe);
      }
    }

    if (beltLayout.overflow) {
      if (!this.overflowText) {
        this.overflowText = floorText({ size: 13, colour: textColour.strong, weight: "700" });
        this.overflowText.anchor.set(0.5);
        this.addChild(this.overflowText);
      }
      this.overflowText.visible = true;
      this.overflowText.text = `+${beltLayout.overflow.count}`;
      this.overflowText.position.set((beltLayout.overflow.at.x - rect.x) * TILE, (beltLayout.overflow.at.y - rect.y) * TILE);
    } else if (this.overflowText) {
      this.overflowText.visible = false;
    }
  }

  /** Advances the surface; does nothing on a stopped belt. */
  advance(deltaMs: number): void {
    if (this.moving) {
      this.surface.tilePosition.x = (this.surface.tilePosition.x + (BELT_SPEED * TILE * deltaMs) / 1000) % TILE;
    }
  }
}
