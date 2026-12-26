// The warning beacon on the roof of a bottleneck: a red dome that flashes, its glow pulsing out over the roof. Lit and still when motion is reduced.
import { Container, Graphics } from "pixi.js";
import { StationState } from "../../api/servedList/StationState";
import { highlightColour, machineColour, stateColour } from "./floorPalette";

const UNLIT_DOME_COLOUR: number = 0x6e1e17;

const GLOW_CENTRE_Y: number = -1;
interface GlowDisc {
  radius: number;
  opacity: number;
}

/** Laid over each other, so the glow fades outwards. */
const GLOW_DISCS: GlowDisc[] = [
  { radius: 20, opacity: 0.12 },
  { radius: 14, opacity: 0.18 },
  { radius: 9, opacity: 0.3 },
];

const BASE_TOP: number = 1;
const BASE_WIDTH: number = 18;
const BASE_HEIGHT: number = 6;
const BASE_CORNER_RADIUS: number = 2;

/** The flat side of the half circles of the dome and of the lens in it. */
const DOME_BOTTOM: number = 2;
const DOME_RADIUS: number = 7;
const DOME_EDGE_THICKNESS: number = 1.4;
const LENS_RADIUS: number = 5.6;
const LENS_HIGHLIGHT_X: number = -2;
const LENS_HIGHLIGHT_Y: number = -1;
const LENS_HIGHLIGHT_RADIUS: number = 1.7;
const LENS_HIGHLIGHT_OPACITY: number = 0.75;

const FLASHES_PER_SECOND: number = 1.1;
/** A `GAIN` is what the height of a flash adds to the look between two flashes. */
const GLOW_OPACITY_BETWEEN_FLASHES: number = 0.15;
const GLOW_OPACITY_GAIN: number = 0.85;
const GLOW_SCALE_BETWEEN_FLASHES: number = 0.8;
const GLOW_SCALE_GAIN: number = 0.35;
const LENS_OPACITY_BETWEEN_FLASHES: number = 0.55;
const LENS_OPACITY_GAIN: number = 0.45;

/** The red light laid over the roof around the dome. */
function drawGlow(glow: Graphics, redColour: number): void {
  for (const { radius, opacity } of GLOW_DISCS) {
    glow.circle(0, GLOW_CENTRE_Y, radius).fill({ color: redColour, alpha: opacity });
  }
}

/** The unlit dome on its base. */
function drawDome(dome: Graphics): void {
  dome.roundRect(-BASE_WIDTH / 2, BASE_TOP, BASE_WIDTH, BASE_HEIGHT, BASE_CORNER_RADIUS).fill(machineColour.edge);
  dome
    .moveTo(-DOME_RADIUS, DOME_BOTTOM)
    .arc(0, DOME_BOTTOM, DOME_RADIUS, Math.PI, 0)
    .lineTo(-DOME_RADIUS, DOME_BOTTOM)
    .fill(UNLIT_DOME_COLOUR)
    .stroke({ width: DOME_EDGE_THICKNESS, color: machineColour.edge });
}

function drawLens(lens: Graphics, redColour: number): void {
  lens.moveTo(-LENS_RADIUS, DOME_BOTTOM).arc(0, DOME_BOTTOM, LENS_RADIUS, Math.PI, 0).lineTo(-LENS_RADIUS, DOME_BOTTOM).fill(redColour);
  lens.circle(LENS_HIGHLIGHT_X, LENS_HIGHLIGHT_Y, LENS_HIGHLIGHT_RADIUS).fill({ color: highlightColour, alpha: LENS_HIGHLIGHT_OPACITY });
}

export class Beacon extends Container {
  private readonly glow: Graphics = new Graphics();
  private readonly dome: Graphics = new Graphics();
  private readonly lens: Graphics = new Graphics();

  constructor() {
    super();
    const redColour: number = stateColour[StationState.Bottleneck];
    drawGlow(this.glow, redColour);
    drawDome(this.dome);
    drawLens(this.lens, redColour);
    this.addChild(this.glow, this.dome, this.lens);
  }

  animate(seconds: number): void {
    const waveLevel: number = Math.max(0, Math.sin(seconds * FLASHES_PER_SECOND * Math.PI * 2));
    const flashLevel: number = waveLevel * waveLevel * waveLevel;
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
