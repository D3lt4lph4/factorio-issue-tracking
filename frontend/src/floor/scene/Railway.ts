// The railway of the lines that ship by train. The track is one loop: it crosses the base under the platforms of the columns
// that flow down and, when some columns flow up, above their platforms along the top; outside the walls it joins the two, or
// goes around the base where there is no station. It passes each wall through a gate.
// Each station has its train: an engine pulling one open wagon per platform, filled according to what that line's train carries,
// with tank wagons between them. The trains stand at their stations at the same time, then all pull away, run the whole loop
// and stop again. Their round is for show: what they carry is written on the platforms.
import { Container, Graphics } from "pixi.js";
import type { RailLayout } from "../layout/floorLayout";
import { railColour, TILE } from "./floorPalette";
import { type LoopPath, loopPath } from "./loopPath";

/** Seconds the train stands at the platforms, then takes to run the loop. */
const STANDING = 40;
const RUNNING = 50;
const WAGON_LENGTH = 3.6 * TILE;
const ENGINE_LENGTH = 4.8 * TILE;
const CAR_WIDTH = 1.25 * TILE;
const COUPLING = 0.35 * TILE;
/** Crates along a full wagon; two abreast. */
const CRATES = 8;
/** How far outside the base the loop runs, and how tight its corners are. */
export const LOOP_OUT = 4;
const LOOP_RADIUS = 6 * TILE;
/** A gate starts opening when a car is this near, and is fully open at half of it. */
const GATE_SIGHT = 7 * TILE;

interface Car {
  body: Graphics;
  /** Where the car's centre is along the loop while the train stands. */
  at: number;
}

function bogies(g: Graphics, length: number): void {
  for (const end of [-1, 1]) {
    g.roundRect(end * length * 0.32 - 15, -CAR_WIDTH / 2 - 4, 30, CAR_WIDTH + 8, 3).fill(0x14171b);
  }
}

/** An open wagon seen from above, centred, heading right, holding `crates` rows of crates from its back. */
function wagon(crates: number): Graphics {
  const g = new Graphics();
  const left = -WAGON_LENGTH / 2;
  const top = -CAR_WIDTH / 2;
  bogies(g, WAGON_LENGTH);
  g.roundRect(left + 4, top + 5, WAGON_LENGTH, CAR_WIDTH, 5).fill({ color: 0x000000, alpha: 0.4 });
  g.roundRect(left, top, WAGON_LENGTH, CAR_WIDTH, 5).fill(railColour.wagon);
  g.roundRect(left + 5, top + 5, WAGON_LENGTH - 10, CAR_WIDTH - 10, 3).fill(railColour.hold);
  const pitch = (WAGON_LENGTH - 16) / CRATES;
  for (let index = 0; index < crates; index += 1) {
    for (const lane of [-1, 1]) {
      const x = left + 9 + index * pitch;
      const y = lane * 10 - 8;
      g.roundRect(x, y, pitch - 3, 16, 2).fill(railColour.load);
      g.rect(x + (pitch - 3) / 2 - 0.5, y, 1, 16).fill({ color: 0x000000, alpha: 0.25 });
    }
  }
  for (let rib = 1; rib < 4; rib += 1) {
    g.rect(left + (WAGON_LENGTH * rib) / 4 - 1, top, 2, 5).fill(railColour.wagonEdge);
    g.rect(left + (WAGON_LENGTH * rib) / 4 - 1, top + CAR_WIDTH - 5, 2, 5).fill(railColour.wagonEdge);
  }
  return g;
}

function tankWagon(length: number): Graphics {
  const g = new Graphics();
  const left = -length / 2;
  const top = -CAR_WIDTH / 2;
  bogies(g, length);
  g.roundRect(left + 4, top + 5, length, CAR_WIDTH, 5).fill({ color: 0x000000, alpha: 0.4 });
  g.roundRect(left, top + 3, length, CAR_WIDTH - 6, 4).fill(railColour.wagonEdge);
  g.roundRect(left + 6, top + 6, length - 12, CAR_WIDTH - 12, (CAR_WIDTH - 12) / 2).fill(railColour.tank);
  g.roundRect(left + 12, top + 10, length - 24, 4, 2).fill({ color: 0xffffff, alpha: 0.22 });
  g.circle(0, 0, 5).fill(railColour.wagonEdge);
  return g;
}

/** The exhaust stack's place ahead of the engine's centre. */
const STACK_AHEAD = ENGINE_LENGTH / 2 - 46;

/** The engine, centred, heading right: a long hood with roof fans and the exhaust stack, the cab behind it, a tapered nose with two lights. */
function engine(): Graphics {
  const g = new Graphics();
  const left = -ENGINE_LENGTH / 2;
  const right = ENGINE_LENGTH / 2;
  const top = -CAR_WIDTH / 2 - 1;
  const height = CAR_WIDTH + 2;
  bogies(g, ENGINE_LENGTH);
  g.roundRect(left + 4, top + 5, ENGINE_LENGTH, height, 8).fill({ color: 0x000000, alpha: 0.4 });
  g.poly([left + 6, top, right - 26, top, right, top + 14, right, top + height - 14, right - 26, top + height, left + 6, top + height]).fill(railColour.engineDark);
  g.poly([left + 9, top + 4, right - 28, top + 4, right - 5, top + 16, right - 5, top + height - 16, right - 28, top + height - 4, left + 9, top + height - 4]).fill(
    railColour.engine,
  );
  g.rect(left + 9, -3, ENGINE_LENGTH - 40, 6).fill(railColour.stripe);
  g.roundRect(left + 14, top + 6, 46, height - 12, 4).fill(railColour.cab);
  g.rect(left + 54, top + 10, 4, height - 20).fill(railColour.glass);
  g.rect(left + 16, top + 12, 3, height - 24).fill(railColour.glass);
  for (let fan = 0; fan < 3; fan += 1) {
    const x = left + 84 + fan * 26;
    g.circle(x, 0, 9).fill(railColour.engineDark);
    g.circle(x, 0, 6).fill(railColour.cab);
    g.rect(x - 6, -0.75, 12, 1.5).fill(railColour.engineDark);
  }
  g.circle(STACK_AHEAD, 0, 7).fill(0x14171b);
  g.circle(STACK_AHEAD, 0, 4).fill(0x2a2f36);
  for (const lamp of [-10, 10]) {
    g.circle(right - 5, lamp, 3).fill(railColour.lamp);
  }
  return g;
}

interface Train {
  cars: Car[];
  /** Where the exhaust stack is along the loop while the train stands. */
  stack: number;
}

export class Railway extends Container {
  private readonly track = new Graphics();
  private readonly couplings = new Graphics();
  private readonly carLayer = new Container();
  private readonly smoke = new Graphics();
  private trains: Train[] = [];
  private path: LoopPath = loopPath(0, 0, 1, 1, 0.25);
  /** Where the track crosses the walls, along the loop: per station, the left wall then the right wall. */
  private gates: number[] = [];
  /** How far the trains are from their stops, along the loop. */
  private run = 0;
  private drawnFor = "";

  /** `rails` are the stations' tracks, `floor` the size of the floor in tiles: the loop goes around it where it has no station. */
  constructor(rails: RailLayout[], floor: { width: number; height: number }) {
    super();
    this.addChild(this.track, this.couplings, this.carLayer, this.smoke);
    this.update(rails, floor);
  }

  update(rails: RailLayout[], floor: { width: number; height: number }): void {
    const drawnFor = JSON.stringify([rails, floor.width, floor.height]);
    if (drawnFor === this.drawnFor) {
      return;
    }
    this.drawnFor = drawnFor;
    const centreOf = (side: "top" | "bottom") => {
      const rail = rails.find((each) => each.side === side);
      return rail ? (rail.rect.y + rail.rect.h / 2) * TILE : null;
    };
    const left = -LOOP_OUT * TILE;
    const right = (floor.width + LOOP_OUT) * TILE;
    const top = centreOf("top") ?? -LOOP_OUT * TILE;
    const bottom = centreOf("bottom") ?? (floor.height + LOOP_OUT) * TILE;
    this.path = loopPath(left, top, right, bottom, LOOP_RADIUS);
    // Along the bottom the loop heads right from its first point; along the top it heads left, after the right side.
    const across = right - left - 2 * LOOP_RADIUS;
    const topStart = across + (Math.PI / 2) * LOOP_RADIUS * 2 + (bottom - top - 2 * LOOP_RADIUS);
    const along = (side: "top" | "bottom", x: number) => (side === "bottom" ? x - (left + LOOP_RADIUS) : topStart + (right - LOOP_RADIUS - x));
    this.gates = rails.flatMap((rail) => [along(rail.side, 0), along(rail.side, floor.width * TILE)]);
    this.drawTrack();

    this.carLayer.removeChildren().forEach((car) => car.destroy());
    this.trains = rails.map((rail) => {
      const cars: Car[] = [];
      const add = (body: Graphics, x: number) => cars.push({ body: this.carLayer.addChild(body), at: along(rail.side, x) });
      const stops = rail.stops;
      const heaviest = Math.max(1, ...stops.map((stop) => stop.loaded));
      stops.forEach((stop, index) => {
        if (index > 0) {
          // Tank wagons fill the room between two platforms' wagons, so the train is one string of close cars.
          const from = stops[index - 1]!.x * TILE + WAGON_LENGTH / 2;
          const room = stop.x * TILE - WAGON_LENGTH / 2 - from;
          const count = Math.round((room - COUPLING) / (WAGON_LENGTH * 0.8 + COUPLING));
          const length = count > 0 ? (room - (count + 1) * COUPLING) / count : 0;
          for (let tank = 0; tank < count; tank += 1) {
            add(tankWagon(length), from + COUPLING + tank * (length + COUPLING) + length / 2);
          }
        }
        add(wagon(stop.loaded > 0 ? Math.max(1, Math.round((stop.loaded / heaviest) * CRATES)) : 0), stop.x * TILE);
      });
      // The engine leads: right of the last wagon on the bottom track, left of the first on the top one.
      const first = stops[0];
      const last = stops[stops.length - 1];
      let stack = 0;
      if (first && last) {
        const gap = WAGON_LENGTH / 2 + COUPLING + ENGINE_LENGTH / 2;
        const x = rail.side === "bottom" ? last.x * TILE + gap : first.x * TILE - gap;
        add(engine(), x);
        stack = along(rail.side, x) + STACK_AHEAD;
      }
      cars.sort((a, b) => a.at - b.at);
      return { cars, stack };
    });
    this.rest();
  }

  /** Ballast, sleepers and the two rails, all along the loop. */
  private drawTrack(): void {
    const g = this.track.clear();
    const { path } = this;
    const count = Math.ceil(path.length / 14);
    const side = (distance: number, offset: number) => {
      const point = path.at(distance);
      return { x: point.x - Math.sin(point.angle) * offset, y: point.y + Math.cos(point.angle) * offset };
    };
    const line = (offset: number) => {
      const start = side(0, offset);
      g.moveTo(start.x, start.y);
      for (let index = 1; index <= count; index += 1) {
        const point = side((index * path.length) / count, offset);
        g.lineTo(point.x, point.y);
      }
    };
    line(0);
    g.stroke({ width: 64, color: railColour.bed, join: "round" });
    for (let index = 0; index < count; index += 1) {
      const from = side((index * path.length) / count, -25);
      const to = side((index * path.length) / count, 25);
      g.moveTo(from.x, from.y).lineTo(to.x, to.y);
    }
    g.stroke({ width: 6, color: railColour.sleeper });
    for (const offset of [-16, 16]) {
      line(offset);
      g.stroke({ width: 4, color: railColour.rail, join: "round" });
    }
  }

  /** The trains stand, then pull away, run the loop and brake back to their stops. */
  animate(seconds: number): void {
    const at = seconds % (STANDING + RUNNING);
    if (at < STANDING) {
      this.place(0, 0);
      return;
    }
    const share = (at - STANDING) / RUNNING;
    // Slow away from the platforms, fast around the base, slow back in.
    const eased = share < 0.5 ? 4 * share * share * share : 1 - Math.pow(-2 * share + 2, 3) / 2;
    this.place(eased * this.path.length, Math.min(1, 12 * share * (1 - share)));
  }

  /** Every car `run` further along the loop than its stop; `speed` (0 to 1) stretches the exhaust behind each engine. */
  private place(run: number, speed: number): void {
    this.run = run;
    const couplings = this.couplings.clear();
    const smoke = this.smoke.clear();
    for (const train of this.trains) {
      let previous: { x: number; y: number } | null = null;
      for (const car of train.cars) {
        const point = this.path.at(car.at + run);
        car.body.position.set(point.x, point.y);
        car.body.rotation = point.angle;
        if (previous) {
          couplings.moveTo(previous.x, previous.y).lineTo(point.x, point.y);
        }
        previous = point;
      }
      if (speed > 0) {
        for (let puff = 0; puff < 8; puff += 1) {
          const point = this.path.at(train.stack + run - puff * (10 + 34 * speed));
          smoke.circle(point.x, point.y, 5 + puff * 2.2).fill({ color: 0xc9d3df, alpha: 0.42 * (1 - puff / 8) });
        }
      }
    }
    couplings.stroke({ width: 6, color: railColour.wagonEdge });
  }

  /**
   * How open each gate is, 0 (closed) to 1: per station, in the order given, the gate in the left wall then the one in
   * the right wall. A gate opens as a car comes near and closes behind the last one.
   */
  gateOpenings(): number[] {
    return this.gates.map((gate) => {
      let nearest = Infinity;
      for (const train of this.trains) {
        for (const car of train.cars) {
          const along = (((car.at + this.run - gate) % this.path.length) + this.path.length) % this.path.length;
          nearest = Math.min(nearest, along, this.path.length - along);
        }
      }
      return Math.max(0, Math.min(1, (GATE_SIGHT - nearest) / (GATE_SIGHT / 2)));
    });
  }

  /** Motion is off: the trains stand at their platforms, no exhaust. */
  rest(): void {
    this.place(0, 0);
  }
}
