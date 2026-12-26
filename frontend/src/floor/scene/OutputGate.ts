// The "output full" signal of a blocked station: a striped boom lowered across the belt at its output port, so nothing leaves.
import { Container, Graphics } from "pixi.js";
import { hazardColour, machineColour, TILE } from "./floorPalette";

/** How much longer the boom is than the belt is wide. */
const BOOM_EXTRA_LENGTH: number = 6;
const BOOM_WIDTH: number = 6;
const BOOM_EDGE_THICKNESS: number = 1;

const POST_LEFT: number = -3;
/** From the top of the boom up to the top of the post. */
const POST_OFFSET_ABOVE_BOOM: number = 6;
const POST_WIDTH: number = 12;
const POST_HEIGHT: number = 10;
const POST_CORNER_RADIUS: number = 2;

/** From one stripe to the next, along the boom. */
const STRIPE_PITCH: number = 7;
const STRIPE_THICKNESS: number = 3.5;
/** How much lower a stripe ends on the right side of the boom than it starts on the left. */
const STRIPE_SLANT_HEIGHT: number = 3.5;

const PIVOT_OFFSET_ABOVE_BOOM: number = 1;
const PIVOT_RADIUS: number = 2;

/** A post beside the belt, at the upper end of the boom. */
function drawPost(g: Graphics, boomLength: number): void {
  g.roundRect(POST_LEFT, -boomLength / 2 - POST_OFFSET_ABOVE_BOOM, POST_WIDTH, POST_HEIGHT, POST_CORNER_RADIUS).fill(machineColour.edge);
}

/** A striped boom across the belt, pointing down the machine's right side. */
function drawBoom(g: Graphics, length: number): void {
  g.rect(0, -length / 2, BOOM_WIDTH, length).fill(hazardColour.dark);
  for (let y: number = -length / 2; y < length / 2; y += STRIPE_PITCH) {
    g.poly([
      0, y,
      BOOM_WIDTH, y + STRIPE_SLANT_HEIGHT,
      BOOM_WIDTH, y + STRIPE_SLANT_HEIGHT + STRIPE_THICKNESS,
      0, y + STRIPE_THICKNESS,
    ]).fill(hazardColour.stripe);
  }
  g.rect(0, -length / 2, BOOM_WIDTH, length).stroke({ width: BOOM_EDGE_THICKNESS, color: hazardColour.dark });
}

function drawPivot(g: Graphics, boomLength: number): void {
  g.circle(BOOM_WIDTH / 2, -boomLength / 2 - PIVOT_OFFSET_ABOVE_BOOM, PIVOT_RADIUS).fill(hazardColour.stripe);
}

export class OutputGate extends Container {
  constructor() {
    super();
    const g: Graphics = new Graphics();
    const boomLength: number = TILE + BOOM_EXTRA_LENGTH;
    drawPost(g, boomLength);
    drawBoom(g, boomLength);
    drawPivot(g, boomLength);
    this.addChild(g);
  }
}
