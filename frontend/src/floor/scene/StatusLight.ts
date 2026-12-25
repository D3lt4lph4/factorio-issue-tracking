// A station's status light. Each state differs in shape as well as colour: running a round lamp, bottleneck a warning triangle,
// blocked a square with a bar, starved an unlit ring, idle a steady ring with a pause mark. A lit lamp breathes gently while motion is allowed.
import { Container, Graphics } from "pixi.js";
import type { StationState } from "../../api/generated/StationState";
import { stateColour } from "./floorPalette";

const RADIUS = 7;
const INK_COLOUR = 0x0d0f12;

export class StatusLight extends Container {
  private readonly glow = new Graphics();
  private readonly lamp = new Graphics();
  private lit = false;

  constructor() {
    super();
    this.addChild(this.glow, this.lamp);
  }

  update(stationState: StationState): void {
    const colour = stateColour[stationState];
    const radius = RADIUS;
    this.lit = stationState !== "starved" && stationState !== "idle";
    this.glow.clear();
    if (this.lit) {
      this.glow.circle(0, 0, radius + 6).fill({ color: colour, alpha: 0.28 });
    }
    this.glow.alpha = 1;
    const lamp = this.lamp.clear();
    switch (stationState) {
      case "running":
        lamp.circle(0, 0, radius).fill(colour).stroke({ width: 1.5, color: INK_COLOUR });
        lamp.circle(-2.2, -2.2, 2).fill({ color: 0xffffff, alpha: 0.55 });
        break;
      case "bottleneck":
        lamp.poly([0, -radius - 1, radius + 1, radius - 1, -radius - 1, radius - 1]).fill(colour).stroke({ width: 1.5, color: INK_COLOUR });
        lamp.rect(-1, -3, 2, 5).fill(INK_COLOUR);
        lamp.rect(-1, 3, 2, 2).fill(INK_COLOUR);
        break;
      case "blocked":
        lamp.rect(-radius + 1, -radius + 1, 2 * radius - 2, 2 * radius - 2).fill(colour).stroke({ width: 1.5, color: INK_COLOUR });
        lamp.rect(-radius + 3, -1.5, 2 * radius - 6, 3).fill(INK_COLOUR);
        break;
      case "starved":
        lamp.circle(0, 0, radius).fill(0x1a1d22).stroke({ width: 2, color: colour });
        break;
      case "idle":
        lamp.circle(0, 0, radius).fill(0x1a1d22).stroke({ width: 2, color: colour });
        lamp.rect(-3, -3.5, 2, 7).fill(colour);
        lamp.rect(1, -3.5, 2, 7).fill(colour);
        break;
    }
  }

  /** `seconds` is the scene's running time. */
  animate(seconds: number): void {
    if (this.lit) {
      this.glow.alpha = 0.65 + 0.35 * Math.sin(seconds * 2.2);
    }
  }

  /** Back to the steady glow, for reduced motion. */
  rest(): void {
    this.glow.alpha = 1;
  }
}
