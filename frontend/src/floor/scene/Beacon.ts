// The warning beacon on the roof of a bottleneck: a red dome that flashes, its glow pulsing out over the roof. Lit and still when motion is reduced.
import { Container, Graphics } from "pixi.js";
import { machineColour, stateColour } from "./floorPalette";

const HIGHLIGHT_COLOUR = 0xffffff;
const UNLIT_DOME_COLOUR = 0x6e1e17;

const GLOW_CENTRE_Y = -1;
/** Laid over each other, so the glow fades outwards. */
const GLOW_DISCS = [
  { radius: 20, opacity: 0.12 },
  { radius: 14, opacity: 0.18 },
  { radius: 9, opacity: 0.3 },
];

const BASE_TOP = 1;
const BASE_WIDTH = 18;
const BASE_HEIGHT = 6;
const BASE_CORNER_RADIUS = 2;

/** The flat side of the half circles of the dome and of the lens in it. */
const DOME_BOTTOM = 2;
const DOME_RADIUS = 7;
const DOME_EDGE_THICKNESS = 1.4;
const LENS_RADIUS = 5.6;
const LENS_HIGHLIGHT_X = -2;
const LENS_HIGHLIGHT_Y = -1;
const LENS_HIGHLIGHT_RADIUS = 1.7;
const LENS_HIGHLIGHT_OPACITY = 0.75;

const FLASHES_PER_SECOND = 1.1;
/** A `GAIN` is what the height of a flash adds to the look between two flashes. */
const GLOW_OPACITY_BETWEEN_FLASHES = 0.15;
const GLOW_OPACITY_GAIN = 0.85;
const GLOW_SCALE_BETWEEN_FLASHES = 0.8;
const GLOW_SCALE_GAIN = 0.35;
const LENS_OPACITY_BETWEEN_FLASHES = 0.55;
const LENS_OPACITY_GAIN = 0.45;

export class Beacon extends Container {
  private readonly glow = new Graphics();
  private readonly dome = new Graphics();
  private readonly lens = new Graphics();

  constructor() {
    super();
    const redColour = stateColour.bottleneck;
    for (const { radius, opacity } of GLOW_DISCS) {
      this.glow.circle(0, GLOW_CENTRE_Y, radius).fill({ color: redColour, alpha: opacity });
    }
    this.dome.roundRect(-BASE_WIDTH / 2, BASE_TOP, BASE_WIDTH, BASE_HEIGHT, BASE_CORNER_RADIUS).fill(machineColour.edge);
    this.dome
      .moveTo(-DOME_RADIUS, DOME_BOTTOM)
      .arc(0, DOME_BOTTOM, DOME_RADIUS, Math.PI, 0)
      .lineTo(-DOME_RADIUS, DOME_BOTTOM)
      .fill(UNLIT_DOME_COLOUR)
      .stroke({ width: DOME_EDGE_THICKNESS, color: machineColour.edge });
    this.lens.moveTo(-LENS_RADIUS, DOME_BOTTOM).arc(0, DOME_BOTTOM, LENS_RADIUS, Math.PI, 0).lineTo(-LENS_RADIUS, DOME_BOTTOM).fill(redColour);
    this.lens.circle(LENS_HIGHLIGHT_X, LENS_HIGHLIGHT_Y, LENS_HIGHLIGHT_RADIUS).fill({ color: HIGHLIGHT_COLOUR, alpha: LENS_HIGHLIGHT_OPACITY });
    this.addChild(this.glow, this.dome, this.lens);
  }

  animate(seconds: number): void {
    const waveLevel = Math.max(0, Math.sin(seconds * FLASHES_PER_SECOND * Math.PI * 2));
    const flashLevel = waveLevel * waveLevel * waveLevel;
    this.glow.alpha = GLOW_OPACITY_BETWEEN_FLASHES + GLOW_OPACITY_GAIN * flashLevel;
    this.glow.scale.set(GLOW_SCALE_BETWEEN_FLASHES + GLOW_SCALE_GAIN * flashLevel);
    this.lens.alpha = LENS_OPACITY_BETWEEN_FLASHES + LENS_OPACITY_GAIN * flashLevel;
  }

  rest(): void {
    this.glow.alpha = 1;
    this.glow.scale.set(1);
    this.lens.alpha = 1;
  }
}
