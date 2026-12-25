// The warning beacon on the roof of a bottleneck: a red dome that flashes, its glow pulsing out over the roof. Lit and still when motion is reduced.
import { Container, Graphics } from "pixi.js";
import { machineColour, stateColour } from "./floorPalette";

/** Flashes per second. */
const FLASHES_PER_SECOND = 1.1;

export class Beacon extends Container {
  private readonly glow = new Graphics();
  private readonly dome = new Graphics();
  private readonly lens = new Graphics();

  constructor() {
    super();
    const redColour = stateColour.bottleneck;
    for (const [radius, alpha] of [
      [20, 0.12],
      [14, 0.18],
      [9, 0.3],
    ] as const) {
      this.glow.circle(0, -1, radius).fill({ color: redColour, alpha });
    }
    this.dome.roundRect(-9, 1, 18, 6, 2).fill(machineColour.edge);
    this.dome.moveTo(-7, 2).arc(0, 2, 7, Math.PI, 0).lineTo(-7, 2).fill(0x6e1e17).stroke({ width: 1.4, color: machineColour.edge });
    this.lens.moveTo(-5.6, 2).arc(0, 2, 5.6, Math.PI, 0).lineTo(-5.6, 2).fill(redColour);
    this.lens.circle(-2, -1, 1.7).fill({ color: 0xffffff, alpha: 0.75 });
    this.addChild(this.glow, this.dome, this.lens);
  }

  animate(seconds: number): void {
    const waveLevel = Math.max(0, Math.sin(seconds * FLASHES_PER_SECOND * Math.PI * 2));
    const flashLevel = waveLevel * waveLevel * waveLevel;
    this.glow.alpha = 0.15 + 0.85 * flashLevel;
    this.glow.scale.set(0.8 + 0.35 * flashLevel);
    this.lens.alpha = 0.55 + 0.45 * flashLevel;
  }

  rest(): void {
    this.glow.alpha = 1;
    this.glow.scale.set(1);
    this.lens.alpha = 1;
  }
}
