// The "output full" signal of a blocked station: a striped boom lowered across the belt at its output port, so nothing leaves.
import { Container, Graphics } from "pixi.js";
import { hazardColour, machineColour, TILE } from "./floorPalette";

export class OutputGate extends Container {
  constructor() {
    super();
    const g = new Graphics();
    const length = TILE + 6;
    // A post beside the belt and a boom across it, pointing down the machine's right side.
    g.roundRect(-3, -length / 2 - 6, 12, 10, 2).fill(machineColour.edge);
    g.rect(0, -length / 2, 6, length).fill(hazardColour.dark);
    for (let y = -length / 2; y < length / 2; y += 7) {
      g.poly([0, y, 6, y + 3.5, 6, y + 7, 0, y + 3.5]).fill(hazardColour.stripe);
    }
    g.rect(0, -length / 2, 6, length).stroke({ width: 1, color: hazardColour.dark });
    g.circle(3, -length / 2 - 1, 2).fill(hazardColour.stripe);
    this.addChild(g);
  }
}
