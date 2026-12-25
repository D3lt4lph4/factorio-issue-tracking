// The turning part of a machine: a fan in a round housing straddling its roof. It turns, calmly, only while the station works.
import { Container, Graphics } from "pixi.js";
import { machineColour } from "./floorPalette";
import { MILLISECONDS_PER_SECOND } from "./timeUnits";

const RADIUS = 10;
/** Radians per second: about one turn in three seconds. */
const SPEED = 2.1;

const HOUSING_RIM_THICKNESS = 2.5;

const BLADE_COUNT = 4;
/** From the centre of the fan to where a blade starts. */
const BLADE_ROOT_DISTANCE = 2;
/** Between the tip of a blade and the housing. */
const BLADE_TIP_GAP = 1.5;
/** How far the tip of a blade spreads on the side it turns towards, and on the side it leaves. */
const BLADE_TIP_LEADING_WIDTH = 3.5;
const BLADE_TIP_TRAILING_WIDTH = 1;
const DIM_BLADES_OPACITY = 0.45;

const HUB_RADIUS = 2.6;
const HUB_EDGE_THICKNESS = 1;

export class MachineRotor extends Container {
  private readonly housing = new Graphics();
  private readonly blades = new Graphics();
  private spinning = false;

  constructor() {
    super();
    this.housing
      .circle(0, 0, RADIUS + HOUSING_RIM_THICKNESS)
      .fill(machineColour.edge)
      .circle(0, 0, RADIUS)
      .fill(machineColour.port);
    for (let bladeIndex = 0; bladeIndex < BLADE_COUNT; bladeIndex += 1) {
      const angle = (bladeIndex * Math.PI) / 2;
      const cos = Math.cos(angle);
      const sin = Math.sin(angle);
      this.blades
        .poly([
          cos * BLADE_ROOT_DISTANCE, sin * BLADE_ROOT_DISTANCE,
          cos * (RADIUS - BLADE_TIP_GAP) - sin * BLADE_TIP_LEADING_WIDTH, sin * (RADIUS - BLADE_TIP_GAP) + cos * BLADE_TIP_LEADING_WIDTH,
          cos * (RADIUS - BLADE_TIP_GAP) + sin * BLADE_TIP_TRAILING_WIDTH, sin * (RADIUS - BLADE_TIP_GAP) - cos * BLADE_TIP_TRAILING_WIDTH,
        ])
        .fill(machineColour.rotor);
    }
    this.blades.circle(0, 0, HUB_RADIUS).fill(machineColour.rotorHub).stroke({ width: HUB_EDGE_THICKNESS, color: machineColour.rotor });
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
