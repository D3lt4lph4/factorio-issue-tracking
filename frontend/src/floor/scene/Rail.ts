// The track under the platforms of the lines that ship by train, and the train that serves them: an engine pulling one open wagon
// per platform, each filled according to what its line's train carries, with tank wagons between them so the cars follow one another closely. The train drives in from the left, slows and stops with
// a wagon under each platform, stands, then pulls away to the right and off the floor; a while later the next one arrives.
// Its coming and going is for show: what it carries is written on the platforms.
import { Container, Graphics } from "pixi.js";
import type { RailLayout } from "../layout/floorLayout";
import { railColour, TILE } from "./floorPalette";

/** Seconds of one round: driving in, standing at the platforms, pulling away, and the track left empty. */
const ARRIVING = 10;
const STANDING = 45;
const LEAVING = 10;
const AWAY = 8;
const ROUND = ARRIVING + STANDING + LEAVING + AWAY;
const WAGON_LENGTH = 3.6 * TILE;
const ENGINE_LENGTH = 4.8 * TILE;
const CAR_WIDTH = 1.25 * TILE;
const COUPLING = 0.35 * TILE;
/** Crates along a full wagon; two abreast. */
const CRATES = 8;

export class Rail extends Container {
  private readonly track = new Graphics();
  private readonly train = new Container();
  private readonly cars = new Graphics();
  private readonly smoke = new Graphics();
  /** How far left of its stop the train starts, and how far right it ends, to be off the track's ends. */
  private arriveFrom = 0;
  private leaveTo = 0;
  /** Where the engine's exhaust stack is, standing. */
  private stack = { x: 0, y: 0 };
  layout!: RailLayout;

  constructor(layout: RailLayout) {
    super();
    this.train.addChild(this.cars, this.smoke);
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
    const centre = y + height / 2;

    // Ballast, sleepers, then the two rails with a light edge.
    const g = this.track.clear();
    g.rect(x, y + 8, width, height - 16).fill(railColour.bed);
    for (let at = x + 4; at < x + width - 6; at += 14) {
      g.rect(at, centre - 25, 6, 50).fill(railColour.sleeper);
    }
    for (const side of [-16, 16]) {
      g.rect(x, centre + side - 2, width, 4).fill(railColour.rail);
      g.rect(x, centre + side - 2, width, 1).fill({ color: 0xffffff, alpha: 0.3 });
    }

    const c = this.cars.clear();
    const stops = layout.stops;
    const first = stops[0];
    const last = stops[stops.length - 1];
    if (!first || !last) {
      return;
    }
    const engineCentre = last.x * TILE + WAGON_LENGTH / 2 + COUPLING + ENGINE_LENGTH / 2;
    const trainLeft = first.x * TILE - WAGON_LENGTH / 2;
    const trainRight = engineCentre + ENGINE_LENGTH / 2;
    this.arriveFrom = -(trainRight - x) - 2 * TILE;
    this.leaveTo = x + width - trainLeft + 2 * TILE;

    // The drawbar joining every car, under them.
    c.rect(trainLeft + 10, centre - 3, engineCentre - trainLeft - 10, 6).fill(railColour.wagonEdge);
    const bogies = (carCentre: number, length: number) => {
      for (const end of [-1, 1]) {
        c.roundRect(carCentre + end * length * 0.32 - 15, centre - CAR_WIDTH / 2 - 4, 30, CAR_WIDTH + 8, 3).fill(0x14171b);
      }
    };
    const heaviest = Math.max(1, ...stops.map((stop) => stop.loaded));
    for (const stop of stops) {
      const carCentre = stop.x * TILE;
      const left = carCentre - WAGON_LENGTH / 2;
      const top = centre - CAR_WIDTH / 2;
      bogies(carCentre, WAGON_LENGTH);
      c.roundRect(left + 4, top + 5, WAGON_LENGTH, CAR_WIDTH, 5).fill({ color: 0x000000, alpha: 0.4 });
      c.roundRect(left, top, WAGON_LENGTH, CAR_WIDTH, 5).fill(railColour.wagon);
      c.roundRect(left + 5, top + 5, WAGON_LENGTH - 10, CAR_WIDTH - 10, 3).fill(railColour.hold);
      // Crates in the open hold, from the back of the wagon: more of them the more its line's train carries.
      const crates = stop.loaded > 0 ? Math.max(1, Math.round((stop.loaded / heaviest) * CRATES)) : 0;
      const pitch = (WAGON_LENGTH - 16) / CRATES;
      for (let index = 0; index < crates; index += 1) {
        for (const lane of [-1, 1]) {
          const crateX = left + 9 + index * pitch;
          const crateY = centre + lane * 10 - 8;
          c.roundRect(crateX, crateY, pitch - 3, 16, 2).fill(railColour.load);
          c.rect(crateX + (pitch - 3) / 2 - 0.5, crateY, 1, 16).fill({ color: 0x000000, alpha: 0.25 });
        }
      }
      // The hold's ribs.
      for (let rib = 1; rib < 4; rib += 1) {
        c.rect(left + (WAGON_LENGTH * rib) / 4 - 1, top, 2, 5).fill(railColour.wagonEdge);
        c.rect(left + (WAGON_LENGTH * rib) / 4 - 1, top + CAR_WIDTH - 5, 2, 5).fill(railColour.wagonEdge);
      }
    }

    // Tank wagons fill the room between two platforms' wagons, so the train is one string of close cars.
    for (let index = 1; index < stops.length; index += 1) {
      const from = stops[index - 1]!.x * TILE + WAGON_LENGTH / 2;
      const room = stops[index]!.x * TILE - WAGON_LENGTH / 2 - from;
      const count = Math.round((room - COUPLING) / (WAGON_LENGTH * 0.8 + COUPLING));
      if (count < 1) {
        continue;
      }
      const length = (room - (count + 1) * COUPLING) / count;
      for (let tank = 0; tank < count; tank += 1) {
        const left = from + COUPLING + tank * (length + COUPLING);
        const top = centre - CAR_WIDTH / 2;
        bogies(left + length / 2, length);
        c.roundRect(left + 4, top + 5, length, CAR_WIDTH, 5).fill({ color: 0x000000, alpha: 0.4 });
        c.roundRect(left, top + 3, length, CAR_WIDTH - 6, 4).fill(railColour.wagonEdge);
        c.roundRect(left + 6, top + 6, length - 12, CAR_WIDTH - 12, (CAR_WIDTH - 12) / 2).fill(railColour.tank);
        c.roundRect(left + 12, top + 10, length - 24, 4, 2).fill({ color: 0xffffff, alpha: 0.22 });
        c.circle(left + length / 2, centre, 5).fill(railColour.wagonEdge);
      }
    }

    // The engine, heading right: a long hood with roof fans and the exhaust stack, the cab behind it, a tapered nose with two lights.
    const left = engineCentre - ENGINE_LENGTH / 2;
    const right = engineCentre + ENGINE_LENGTH / 2;
    const top = centre - CAR_WIDTH / 2 - 1;
    const bodyHeight = CAR_WIDTH + 2;
    bogies(engineCentre, ENGINE_LENGTH);
    c.roundRect(left + 4, top + 5, ENGINE_LENGTH, bodyHeight, 8).fill({ color: 0x000000, alpha: 0.4 });
    c.poly([left + 6, top, right - 26, top, right, top + 14, right, top + bodyHeight - 14, right - 26, top + bodyHeight, left + 6, top + bodyHeight])
      .fill(railColour.engineDark);
    c.poly([left + 9, top + 4, right - 28, top + 4, right - 5, top + 16, right - 5, top + bodyHeight - 16, right - 28, top + bodyHeight - 4, left + 9, top + bodyHeight - 4])
      .fill(railColour.engine);
    c.rect(left + 9, centre - 3, ENGINE_LENGTH - 40, 6).fill(railColour.stripe);
    // Cab, with its windscreen towards the hood and a rear window.
    c.roundRect(left + 14, top + 6, 46, bodyHeight - 12, 4).fill(railColour.cab);
    c.rect(left + 54, top + 10, 4, bodyHeight - 20).fill(railColour.glass);
    c.rect(left + 16, top + 12, 3, bodyHeight - 24).fill(railColour.glass);
    for (let fan = 0; fan < 3; fan += 1) {
      const fanX = left + 84 + fan * 26;
      c.circle(fanX, centre, 9).fill(railColour.engineDark);
      c.circle(fanX, centre, 6).fill(railColour.cab);
      c.rect(fanX - 6, centre - 0.75, 12, 1.5).fill(railColour.engineDark);
    }
    this.stack = { x: right - 46, y: centre };
    c.circle(this.stack.x, this.stack.y, 7).fill(0x14171b);
    c.circle(this.stack.x, this.stack.y, 4).fill(0x2a2f36);
    for (const lamp of [-10, 10]) {
      c.circle(right - 5, centre + lamp, 3).fill(railColour.lamp);
    }
    this.rest();
  }

  animate(seconds: number): void {
    // The first train is already standing when the floor opens.
    const at = (seconds + ARRIVING) % ROUND;
    if (at < ARRIVING) {
      const left = 1 - at / ARRIVING;
      this.show(this.arriveFrom * left * left * left, seconds, left);
    } else if (at < ARRIVING + STANDING) {
      this.rest();
    } else if (at < ARRIVING + STANDING + LEAVING) {
      const gone = (at - ARRIVING - STANDING) / LEAVING;
      this.show(this.leaveTo * gone * gone * gone, seconds, 0.4 + gone);
    } else {
      this.train.visible = false;
    }
  }

  /** The train moved by `offset`, its exhaust trailing behind it the faster it goes. */
  private show(offset: number, seconds: number, speed: number): void {
    this.train.visible = true;
    this.train.x = offset;
    const s = this.smoke.clear();
    for (let puff = 0; puff < 7; puff += 1) {
      const age = (seconds * 0.8 + puff / 7) % 1;
      s.circle(this.stack.x - age * (40 + 160 * speed), this.stack.y - age * 22, 5 + age * 13).fill({ color: 0xc9d3df, alpha: (1 - age) * 0.4 });
    }
  }

  /** Motion is off, or the train stands: at the platforms, no exhaust. */
  rest(): void {
    this.train.visible = true;
    this.train.x = 0;
    this.smoke.clear();
  }
}
