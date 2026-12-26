// Switches between the detailed floor and the simplified one as the zoom changes, cross-fading the two sets of layers (see layout/detailLevel for the levels).
import type { Container } from "pixi.js";
import { detailLevel } from "../layout/detailLevel";

/** No level has been applied yet: any level differs from it. */
const LEVEL_BEFORE_FIRST_ZOOM: number = -1;
/** A smaller change is not worth redrawing. */
const SMALLEST_APPLIED_LEVEL_CHANGE: number = 0.002;
/** Up to this level the detailed layers are too faint to be seen. */
const DETAILED_HIDDEN_UP_TO_LEVEL: number = 0.01;
/** From this level on the simplified layers are too faint to be seen. */
const SIMPLIFIED_HIDDEN_FROM_LEVEL: number = 0.99;

export class DetailLevel {
  private level: number = LEVEL_BEFORE_FIRST_ZOOM;

  constructor(
    private readonly detailed: readonly Container[],
    private readonly simplified: readonly Container[],
  ) {}

  /** 1 when fully detailed, 0 when fully simplified. */
  get current(): number {
    return this.level;
  }

  apply(pixelsPerTile: number): void {
    const level: number = detailLevel(pixelsPerTile);
    if (Math.abs(level - this.level) < SMALLEST_APPLIED_LEVEL_CHANGE) {
      return;
    }
    this.level = level;
    for (let index: number = 0; index < this.detailed.length; index += 1) {
      const layer: Container = this.detailed[index]!;
      layer.alpha = level;
      layer.visible = level > DETAILED_HIDDEN_UP_TO_LEVEL;
    }
    for (let index: number = 0; index < this.simplified.length; index += 1) {
      const layer: Container = this.simplified[index]!;
      layer.alpha = 1 - level;
      layer.visible = level < SIMPLIFIED_HIDDEN_FROM_LEVEL;
    }
  }
}
