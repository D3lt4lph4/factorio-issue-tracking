// A belt: a steel band with rails, rollers and chevrons pointing the way items go. Its surface moves when the belt is moving and stands still, tinted, when it is stopped.
import { Container, Graphics, Rectangle, type Renderer, type Texture, TilingSprite } from "pixi.js";
import type { BeltState } from "../../api/generated/BeltState";
import type { BeltLayout } from "../layout/floorLayout";
import { floorText } from "./floorText";
import { beltColour, TILE, textColour } from "./floorPalette";

/** Tiles per second. */
const SPEED = 0.8;

export type BeltTextures = Record<BeltState, Texture>;

/** One tile of belt surface, pointing east. Made once per scene and shared by all belts. */
export function createBeltTextures(renderer: Renderer): BeltTextures {
  const make = (state: BeltState): Texture => {
    const colour = beltColour[state];
    const rail = 5;
    const surface = new Graphics();
    surface.rect(0, 0, TILE, TILE).fill(colour.base);
    surface.rect(0, rail, 2, TILE - 2 * rail).fill(colour.slat);
    surface.rect(TILE / 2, rail, 1, TILE - 2 * rail).fill(colour.slat);
    surface
      .moveTo(TILE * 0.32, TILE * 0.3)
      .lineTo(TILE * 0.56, TILE * 0.5)
      .lineTo(TILE * 0.32, TILE * 0.7)
      .stroke({ width: 4, color: colour.chevron, cap: "round", join: "round" });
    surface.rect(0, 0, TILE, rail).fill(colour.rail);
    surface.rect(0, TILE - rail, TILE, rail).fill(colour.rail);
    for (const x of [TILE * 0.25, TILE * 0.75]) {
      surface.rect(x - 1.5, 1, 3, rail - 2).fill(colour.roller);
      surface.rect(x - 1.5, TILE - rail + 1, 3, rail - 2).fill(colour.roller);
    }
    const texture = renderer.generateTexture({ target: surface, frame: new Rectangle(0, 0, TILE, TILE), resolution: 2 });
    surface.destroy();
    return texture;
  };
  return { moving: make("moving"), stopped: make("stopped") };
}

export class Belt extends Container {
  private readonly surface: TilingSprite;
  private readonly moving: boolean;

  constructor(readonly layout: BeltLayout, textures: BeltTextures) {
    super();
    const { rect, flow, state } = layout;
    this.moving = state === "moving";
    const length = (flow === "east" ? rect.w : rect.h) * TILE;
    this.surface = new TilingSprite({ texture: textures[state], width: length, height: TILE });
    this.addChild(this.surface);
    this.addChild(new Graphics().rect(0, 0, length, TILE).stroke({ width: 1, color: 0x000000, alpha: 0.45 }));

    if (flow === "east") {
      this.position.set(rect.x * TILE, rect.y * TILE);
    } else if (flow === "south") {
      this.position.set((rect.x + rect.w) * TILE, rect.y * TILE);
      this.rotation = Math.PI / 2;
    } else {
      this.position.set(rect.x * TILE, (rect.y + rect.h) * TILE);
      this.rotation = -Math.PI / 2;
    }

    if (layout.overflow) {
      const count = floorText(`+${layout.overflow.count}`, { size: 13, colour: textColour.strong, weight: "700" });
      count.anchor.set(0.5);
      count.position.set((layout.overflow.at.x - rect.x) * TILE, (layout.overflow.at.y - rect.y) * TILE);
      this.addChild(count);
    }
  }

  /** Advances the surface; does nothing on a stopped belt. */
  advance(deltaMs: number): void {
    if (this.moving) {
      this.surface.tilePosition.x = (this.surface.tilePosition.x + (SPEED * TILE * deltaMs) / 1000) % TILE;
    }
  }
}
