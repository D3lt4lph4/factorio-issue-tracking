// A station's status light. Each state differs in shape as well as colour: running a round lamp, bottleneck a warning triangle,
// blocked a square with a bar, starved an unlit ring, idle a steady ring with a pause mark. A lit lamp breathes gently while motion is allowed.
import { Container, Graphics } from "pixi.js";
import type { StationState } from "../../api/generated/StationState";
import { stateColour } from "./floorPalette";

const RADIUS = 7;
const INK_COLOUR = 0x0d0f12;
const UNLIT_COLOUR = 0x1a1d22;
/** The dark edge of a lit lamp. */
const LAMP_EDGE_THICKNESS = 1.5;

/** How far the glow reaches beyond the lamp. */
const GLOW_REACH = 6;
const GLOW_OPACITY = 0.28;
/** The glow breathes between this opacity plus and minus the amplitude. */
const BREATHING_MIDDLE_OPACITY = 0.65;
const BREATHING_OPACITY_AMPLITUDE = 0.35;
/** Radians per second: about one breath in three seconds. */
const BREATHING_SPEED = 2.2;

/** The highlight of the round lamp lies this far left of its centre and above it. */
const HIGHLIGHT_OFFSET = 2.2;
const HIGHLIGHT_RADIUS = 2;
const HIGHLIGHT_COLOUR = 0xffffff;
const HIGHLIGHT_OPACITY = 0.55;

/** How far the tip and the two lower corners of the triangle reach beyond the round lamp. */
const TRIANGLE_OVERHANG_WIDTH = 1;
/** The base of the triangle lies this far above the bottom of the round lamp. */
const TRIANGLE_BASE_OFFSET_FROM_BOTTOM = 1;
const EXCLAMATION_MARK_WIDTH = 2;
const EXCLAMATION_STROKE_TOP = -3;
const EXCLAMATION_STROKE_HEIGHT = 5;
const EXCLAMATION_DOT_TOP = 3;
const EXCLAMATION_DOT_HEIGHT = 2;

/** The square is this much smaller than the round lamp, on each side. */
const SQUARE_INSET_WIDTH = 1;
const SQUARE_BAR_INSET_WIDTH = 3;
const SQUARE_BAR_THICKNESS = 3;

const RING_THICKNESS = 2;
const PAUSE_BAR_WIDTH = 2;
const PAUSE_BAR_HEIGHT = 7;
const PAUSE_BAR_GAP = 2;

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
      this.glow.circle(0, 0, radius + GLOW_REACH).fill({ color: colour, alpha: GLOW_OPACITY });
    }
    this.glow.alpha = 1;
    const lamp = this.lamp.clear();
    switch (stationState) {
      case "running":
        lamp.circle(0, 0, radius).fill(colour).stroke({ width: LAMP_EDGE_THICKNESS, color: INK_COLOUR });
        lamp.circle(-HIGHLIGHT_OFFSET, -HIGHLIGHT_OFFSET, HIGHLIGHT_RADIUS).fill({ color: HIGHLIGHT_COLOUR, alpha: HIGHLIGHT_OPACITY });
        break;
      case "bottleneck":
        lamp
          .poly([
            0, -radius - TRIANGLE_OVERHANG_WIDTH,
            radius + TRIANGLE_OVERHANG_WIDTH, radius - TRIANGLE_BASE_OFFSET_FROM_BOTTOM,
            -radius - TRIANGLE_OVERHANG_WIDTH, radius - TRIANGLE_BASE_OFFSET_FROM_BOTTOM,
          ])
          .fill(colour)
          .stroke({ width: LAMP_EDGE_THICKNESS, color: INK_COLOUR });
        lamp.rect(-EXCLAMATION_MARK_WIDTH / 2, EXCLAMATION_STROKE_TOP, EXCLAMATION_MARK_WIDTH, EXCLAMATION_STROKE_HEIGHT).fill(INK_COLOUR);
        lamp.rect(-EXCLAMATION_MARK_WIDTH / 2, EXCLAMATION_DOT_TOP, EXCLAMATION_MARK_WIDTH, EXCLAMATION_DOT_HEIGHT).fill(INK_COLOUR);
        break;
      case "blocked":
        lamp
          .rect(-radius + SQUARE_INSET_WIDTH, -radius + SQUARE_INSET_WIDTH, 2 * radius - 2 * SQUARE_INSET_WIDTH, 2 * radius - 2 * SQUARE_INSET_WIDTH)
          .fill(colour)
          .stroke({ width: LAMP_EDGE_THICKNESS, color: INK_COLOUR });
        lamp.rect(-radius + SQUARE_BAR_INSET_WIDTH, -SQUARE_BAR_THICKNESS / 2, 2 * radius - 2 * SQUARE_BAR_INSET_WIDTH, SQUARE_BAR_THICKNESS).fill(INK_COLOUR);
        break;
      case "starved":
        lamp.circle(0, 0, radius).fill(UNLIT_COLOUR).stroke({ width: RING_THICKNESS, color: colour });
        break;
      case "idle":
        lamp.circle(0, 0, radius).fill(UNLIT_COLOUR).stroke({ width: RING_THICKNESS, color: colour });
        lamp.rect(-PAUSE_BAR_GAP / 2 - PAUSE_BAR_WIDTH, -PAUSE_BAR_HEIGHT / 2, PAUSE_BAR_WIDTH, PAUSE_BAR_HEIGHT).fill(colour);
        lamp.rect(PAUSE_BAR_GAP / 2, -PAUSE_BAR_HEIGHT / 2, PAUSE_BAR_WIDTH, PAUSE_BAR_HEIGHT).fill(colour);
        break;
    }
  }

  /** `seconds` is the scene's running time. */
  animate(seconds: number): void {
    if (this.lit) {
      this.glow.alpha = BREATHING_MIDDLE_OPACITY + BREATHING_OPACITY_AMPLITUDE * Math.sin(seconds * BREATHING_SPEED);
    }
  }

  /** Back to the steady glow, for reduced motion. */
  rest(): void {
    this.glow.alpha = 1;
  }
}
