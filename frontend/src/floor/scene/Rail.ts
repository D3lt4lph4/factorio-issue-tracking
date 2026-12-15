// The track along the platforms of the lines that ship by train, and the train standing on it: an engine at the head and one
// wagon at each platform, showing a load when its line's train carries something. For show, the train leaves now and then
// and another pulls in; what it carries is on the platforms, not here.
import { Container, Graphics } from "pixi.js";
import type { RailLayout } from "../layout/floorLayout";
import { railColour, TILE } from "./floorPalette";

/** Seconds a train stands at the platforms, then takes to leave, then to pull in. */
const STANDING = 50;
const MOVING = 6;
const WAGON_LENGTH = 2.2 * TILE;
const WAGON_WIDTH = 1.1 * TILE;

export class Rail extends Container {
  private readonly track = new Graphics();
  private readonly train = new Container();
  private readonly cars = new Graphics();
  private travel = 0;
  layout!: RailLayout;

  constructor(layout: RailLayout) {
    super();
    this.train.addChild(this.cars);
    this.addChild(this.track, this.train);
    this.update(layout);
  }

  update(layout: RailLayout): void {
    this.layout = layout;
    const { rect } = layout;
    const x = rect.x * TILE;
    const y = rect.y * TILE;
    const width = rect.w * TILE;
    const height = rect.h * TILE;
    const centre = x + width / 2;
    this.travel = height + 4 * TILE;

    const g = this.track.clear();
    g.rect(x + 6, y, width - 12, height).fill(railColour.bed);
    for (let at = y + 6; at < y + height - 4; at += 13) {
      g.rect(centre - 24, at, 48, 6).fill(railColour.sleeper);
    }
    for (const side of [-15, 15]) {
      g.rect(centre + side - 2, y, 4, height).fill(railColour.rail);
      g.rect(centre + side - 2, y, 1, height).fill({ color: 0xffffff, alpha: 0.3 });
    }

    const c = this.cars.clear();
    const car = (centreY: number, loaded: boolean) => {
      const top = centreY - WAGON_LENGTH / 2;
      c.roundRect(centre - WAGON_WIDTH / 2 + 3, top + 4, WAGON_WIDTH, WAGON_LENGTH, 5).fill({ color: 0x000000, alpha: 0.4 });
      c.roundRect(centre - WAGON_WIDTH / 2, top, WAGON_WIDTH, WAGON_LENGTH, 5).fill(railColour.wagonEdge);
      c.roundRect(centre - WAGON_WIDTH / 2 + 4, top + 4, WAGON_WIDTH - 8, WAGON_LENGTH - 8, 3).fill(railColour.wagon);
      if (loaded) {
        // Crates seen from above.
        for (let row = 0; row < 3; row += 1) {
          for (const column of [-1, 1]) {
            c.roundRect(centre + column * 9 - 7, top + 10 + row * 24, 14, 18, 2).fill(railColour.load);
          }
        }
      }
    };
    layout.stops.forEach((stop) => car(stop.y * TILE, stop.loaded > 0));
    // The engine, ahead of the first wagon, heading north: boiler, cab and a headlight.
    const first = layout.stops[0];
    if (first) {
      const top = first.y * TILE - WAGON_LENGTH / 2 - 6 - WAGON_LENGTH * 0.85;
      const length = WAGON_LENGTH * 0.85;
      c.roundRect(centre - WAGON_WIDTH / 2 + 3, top + 4, WAGON_WIDTH, length, 8).fill({ color: 0x000000, alpha: 0.4 });
      c.roundRect(centre - WAGON_WIDTH / 2, top, WAGON_WIDTH, length, 8).fill(railColour.engineDark);
      c.roundRect(centre - WAGON_WIDTH / 2 + 4, top + 4, WAGON_WIDTH - 8, length - 8, 6).fill(railColour.engine);
      c.roundRect(centre - WAGON_WIDTH / 2 + 6, top + length - 30, WAGON_WIDTH - 12, 22, 3).fill(railColour.cab);
      c.circle(centre, top + 12, 5).fill(railColour.engineDark);
      c.circle(centre, top + 5, 3).fill(0xfff3b0);
    }
    this.rest();
  }

  /** The train stands, then leaves north while fading, and another pulls in from the south. */
  animate(seconds: number): void {
    const phase = seconds % (STANDING + 2 * MOVING);
    if (phase < STANDING) {
      this.rest();
    } else if (phase < STANDING + MOVING) {
      const share = (phase - STANDING) / MOVING;
      this.train.y = -this.travel * share * share;
      this.train.alpha = 1 - share;
    } else {
      const share = 1 - (phase - STANDING - MOVING) / MOVING;
      this.train.y = this.travel * share * share;
      this.train.alpha = 1 - share;
    }
  }

  /** Motion is off: the train stands at the platforms. */
  rest(): void {
    this.train.y = 0;
    this.train.alpha = 1;
  }
}
