// The turning part of a machine: a fan in a round housing straddling its roof. It turns, calmly, only while the station works.
import { Container, Graphics } from "pixi.js";
import { machineColour } from "./floorPalette";

const RADIUS = 10;
/** Radians per second: about one turn in three seconds. */
const SPEED = 2.1;

export class MachineRotor extends Container {
  private readonly housing = new Graphics();
  private readonly blades = new Graphics();
  private spinning = false;

  constructor() {
    super();
    this.housing
      .circle(0, 0, RADIUS + 2.5)
      .fill(machineColour.edge)
      .circle(0, 0, RADIUS)
      .fill(machineColour.port);
    for (let bladeIndex = 0; bladeIndex < 4; bladeIndex += 1) {
      const angle = (bladeIndex * Math.PI) / 2;
      const cos = Math.cos(angle);
      const sin = Math.sin(angle);
      this.blades
        .poly([cos * 2, sin * 2, cos * (RADIUS - 1.5) - sin * 3.5, sin * (RADIUS - 1.5) + cos * 3.5, cos * (RADIUS - 1.5) + sin * 1, sin * (RADIUS - 1.5) - cos * 1])
        .fill(machineColour.rotor);
    }
    this.blades.circle(0, 0, 2.6).fill(machineColour.rotorHub).stroke({ width: 1, color: machineColour.rotor });
    this.addChild(this.housing, this.blades);
  }

  setSpinning(spinning: boolean, dim: boolean): void {
    this.spinning = spinning;
    this.blades.alpha = dim ? 0.45 : 1;
  }

  advance(deltaMs: number): void {
    if (this.spinning) {
      this.blades.rotation = (this.blades.rotation + (SPEED * deltaMs) / 1000) % (Math.PI * 2);
    }
  }
}
