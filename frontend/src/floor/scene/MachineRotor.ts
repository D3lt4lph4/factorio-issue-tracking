// The turning part of a machine: a fan in a round housing straddling its roof. It turns, calmly, only while the station works.
import { Container, Graphics } from "pixi.js";
import { machineColour } from "./floorPalette";
import { MILLISECONDS_PER_SECOND } from "./timeUnits";

const RADIUS: number = 10;
/** Radians per second: about one turn in three seconds. */
const SPEED: number = 2.1;

const HOUSING_RIM_THICKNESS: number = 2.5;

const BLADE_COUNT: number = 4;
/** From the centre of the fan to where a blade starts. */
const BLADE_ROOT_DISTANCE: number = 2;
/** Between the tip of a blade and the housing. */
const BLADE_TIP_GAP: number = 1.5;
/** How far the tip of a blade spreads on the side it turns towards, and on the side it leaves. */
const BLADE_TIP_LEADING_WIDTH: number = 3.5;
const BLADE_TIP_TRAILING_WIDTH: number = 1;
const DIM_BLADES_OPACITY: number = 0.45;

const HUB_RADIUS: number = 2.6;
const HUB_EDGE_THICKNESS: number = 1;

function drawFanHousing(housing: Graphics): void {
  housing
    .circle(0, 0, RADIUS + HOUSING_RIM_THICKNESS)
    .fill(machineColour.edge)
    .circle(0, 0, RADIUS)
    .fill(machineColour.port);
}

function drawBlades(blades: Graphics): void {
  for (let bladeIndex: number = 0; bladeIndex < BLADE_COUNT; bladeIndex += 1) {
    const angle: number = (bladeIndex * Math.PI) / 2;
    const cos: number = Math.cos(angle);
    const sin: number = Math.sin(angle);
    blades
      .poly([
        cos * BLADE_ROOT_DISTANCE, sin * BLADE_ROOT_DISTANCE,
        cos * (RADIUS - BLADE_TIP_GAP) - sin * BLADE_TIP_LEADING_WIDTH, sin * (RADIUS - BLADE_TIP_GAP) + cos * BLADE_TIP_LEADING_WIDTH,
        cos * (RADIUS - BLADE_TIP_GAP) + sin * BLADE_TIP_TRAILING_WIDTH, sin * (RADIUS - BLADE_TIP_GAP) - cos * BLADE_TIP_TRAILING_WIDTH,
      ])
      .fill(machineColour.rotor);
  }
}

function drawHub(blades: Graphics): void {
  blades.circle(0, 0, HUB_RADIUS).fill(machineColour.rotorHub).stroke({ width: HUB_EDGE_THICKNESS, color: machineColour.rotor });
}

export class MachineRotor extends Container {
  private readonly housing: Graphics = new Graphics();
  private readonly blades: Graphics = new Graphics();
  private spinning: boolean = false;

  constructor() {
    super();
    drawFanHousing(this.housing);
    drawBlades(this.blades);
    drawHub(this.blades);
    this.addChild(this.housing, this.blades);
  }

  setSpinning(spinning: boolean, dim: boolean): void {
    this.spinning = spinning;
    this.blades.alpha = dim ? DIM_BLADES_OPACITY : 1;
  }

  advance(deltaMs: number): void {
    if (this.spinning) {
      this.blades.rotation = (this.blades.rotation + (SPEED * deltaMs) / MILLISECONDS_PER_SECOND) % (Math.PI * 2);
    }
  }
}
