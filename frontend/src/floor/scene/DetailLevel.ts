// Switches between the detailed floor and the simplified one as the zoom changes, cross-fading the two sets of layers (see layout/detailLevel for the levels).
import type { Container } from "pixi.js";
import { detailLevel } from "../layout/detailLevel";

export class DetailLevel {
  private level = -1;

  constructor(
    private readonly detailed: readonly Container[],
    private readonly simplified: readonly Container[],
  ) {}

  /** 1 when fully detailed, 0 when fully simplified. */
  get current(): number {
    return this.level;
  }

  apply(pixelsPerTile: number): void {
    const level = detailLevel(pixelsPerTile);
    if (Math.abs(level - this.level) < 0.002) {
      return;
    }
    this.level = level;
    for (let index = 0; index < this.detailed.length; index += 1) {
      const layer = this.detailed[index]!;
      layer.alpha = level;
      layer.visible = level > 0.01;
    }
    for (let index = 0; index < this.simplified.length; index += 1) {
      const layer = this.simplified[index]!;
      layer.alpha = 1 - level;
      layer.visible = level < 0.99;
    }
  }
}
