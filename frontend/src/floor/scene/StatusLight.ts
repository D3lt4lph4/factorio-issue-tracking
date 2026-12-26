// A station's status light. Each state differs in shape as well as colour: running a round lamp, bottleneck a warning triangle,
// blocked a square with a bar, starved an unlit ring, idle a steady ring with a pause mark. A lit lamp breathes gently while motion is allowed.
import { Container, Graphics } from "pixi.js";
import { StationState } from "../../api/servedList/StationState";
import { highlightColour, stateColour } from "./floorPalette";

const RADIUS: number = 7;
const INK_COLOUR: number = 0x0d0f12;
const UNLIT_COLOUR: number = 0x1a1d22;
/** The dark edge of a lit lamp. */
const LAMP_EDGE_THICKNESS: number = 1.5;

/** How far the glow reaches beyond the lamp. */
const GLOW_REACH: number = 6;
const GLOW_OPACITY: number = 0.28;
/** The glow breathes between this opacity plus and minus the amplitude. */
const BREATHING_MIDDLE_OPACITY: number = 0.65;
const BREATHING_OPACITY_AMPLITUDE: number = 0.35;
/** Radians per second: about one breath in three seconds. */
const BREATHING_SPEED: number = 2.2;

/** The highlight of the round lamp lies this far left of its centre and above it. */
const HIGHLIGHT_OFFSET: number = 2.2;
const HIGHLIGHT_RADIUS: number = 2;
const HIGHLIGHT_OPACITY: number = 0.55;

/** How far the tip and the two lower corners of the triangle reach beyond the round lamp. */
const TRIANGLE_OVERHANG_WIDTH: number = 1;
/** The base of the triangle lies this far above the bottom of the round lamp. */
const TRIANGLE_BASE_OFFSET_FROM_BOTTOM: number = 1;
const EXCLAMATION_MARK_WIDTH: number = 2;
const EXCLAMATION_STROKE_TOP: number = -3;
const EXCLAMATION_STROKE_HEIGHT: number = 5;
const EXCLAMATION_DOT_TOP: number = 3;
const EXCLAMATION_DOT_HEIGHT: number = 2;

/** The square is this much smaller than the round lamp, on each side. */
const SQUARE_INSET_WIDTH: number = 1;
const SQUARE_BAR_INSET_WIDTH: number = 3;
const SQUARE_BAR_THICKNESS: number = 3;

const RING_THICKNESS: number = 2;
const PAUSE_BAR_WIDTH: number = 2;
const PAUSE_BAR_HEIGHT: number = 7;
const PAUSE_BAR_GAP: number = 2;

export class StatusLight extends Container {
  private readonly glow: Graphics = new Graphics();
  private readonly lamp: Graphics = new Graphics();
  private lit: boolean = false;

  constructor() {
    super();
    this.addChild(this.glow, this.lamp);
  }

  update(stationState: StationState): void {
    const colour: number = stateColour[stationState];
    const radius: number = RADIUS;
    this.lit = stationState !== StationState.Starved && stationState !== StationState.Idle;
    this.glow.clear();
    if (this.lit) {
      this.glow.circle(0, 0, radius + GLOW_REACH).fill({ color: colour, alpha: GLOW_OPACITY });
    }
    this.glow.alpha = 1;
    const lamp: Graphics = this.lamp.clear();
    switch (stationState) {
      case StationState.Running:
        lamp.circle(0, 0, radius).fill(colour).stroke({ width: LAMP_EDGE_THICKNESS, color: INK_COLOUR });
        lamp.circle(-HIGHLIGHT_OFFSET, -HIGHLIGHT_OFFSET, HIGHLIGHT_RADIUS).fill({ color: highlightColour, alpha: HIGHLIGHT_OPACITY });
        break;
      case StationState.Bottleneck:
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
      case StationState.Blocked:
        lamp
          .rect(-radius + SQUARE_INSET_WIDTH, -radius + SQUARE_INSET_WIDTH, 2 * radius - 2 * SQUARE_INSET_WIDTH, 2 * radius - 2 * SQUARE_INSET_WIDTH)
          .fill(colour)
          .stroke({ width: LAMP_EDGE_THICKNESS, color: INK_COLOUR });
        lamp.rect(-radius + SQUARE_BAR_INSET_WIDTH, -SQUARE_BAR_THICKNESS / 2, 2 * radius - 2 * SQUARE_BAR_INSET_WIDTH, SQUARE_BAR_THICKNESS).fill(INK_COLOUR);
        break;
      case StationState.Starved:
        lamp.circle(0, 0, radius).fill(UNLIT_COLOUR).stroke({ width: RING_THICKNESS, color: colour });
        break;
      case StationState.Idle:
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
