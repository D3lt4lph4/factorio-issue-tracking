// The "output full" signal of a blocked station: a striped boom lowered across the belt at its output port, so nothing leaves.
import { Container, Graphics } from "pixi.js";
import { hazardColour, machineColour, TILE } from "./floorPalette";

/** How much longer the boom is than the belt is wide. */
const BOOM_EXTRA_LENGTH = 6;
const BOOM_WIDTH = 6;
const BOOM_EDGE_THICKNESS = 1;

const POST_LEFT = -3;
/** From the top of the boom up to the top of the post. */
const POST_OFFSET_ABOVE_BOOM = 6;
const POST_WIDTH = 12;
const POST_HEIGHT = 10;
const POST_CORNER_RADIUS = 2;

/** From one stripe to the next, along the boom. */
const STRIPE_PITCH = 7;
const STRIPE_THICKNESS = 3.5;
/** How much lower a stripe ends on the right side of the boom than it starts on the left. */
const STRIPE_SLANT_HEIGHT = 3.5;

const PIVOT_OFFSET_ABOVE_BOOM = 1;
const PIVOT_RADIUS = 2;

export class OutputGate extends Container {
  constructor() {
    super();
    const g = new Graphics();
    const length = TILE + BOOM_EXTRA_LENGTH;
    // A post beside the belt and a boom across it, pointing down the machine's right side.
    g.roundRect(POST_LEFT, -length / 2 - POST_OFFSET_ABOVE_BOOM, POST_WIDTH, POST_HEIGHT, POST_CORNER_RADIUS).fill(machineColour.edge);
    g.rect(0, -length / 2, BOOM_WIDTH, length).fill(hazardColour.dark);
    for (let y = -length / 2; y < length / 2; y += STRIPE_PITCH) {
      g.poly([
        0, y,
        BOOM_WIDTH, y + STRIPE_SLANT_HEIGHT,
        BOOM_WIDTH, y + STRIPE_SLANT_HEIGHT + STRIPE_THICKNESS,
        0, y + STRIPE_THICKNESS,
      ]).fill(hazardColour.stripe);
    }
    g.rect(0, -length / 2, BOOM_WIDTH, length).stroke({ width: BOOM_EDGE_THICKNESS, color: hazardColour.dark });
    g.circle(BOOM_WIDTH / 2, -length / 2 - PIVOT_OFFSET_ABOVE_BOOM, PIVOT_RADIUS).fill(hazardColour.stripe);
    this.addChild(g);
  }
}
