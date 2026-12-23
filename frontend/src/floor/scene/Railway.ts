// The railway of the lines that ship by train. The track is one closed loop linking the factories: it crosses the columns
// that flow up above their platforms and those that flow down under them, passing each wall through a gate, and runs past
// the depot outside the main factory.
// Each station has its train: an engine pulling one open wagon per platform, filled according to what that line's train carries,
// with tank wagons between them. The trains stand at their stations at the same time, then all pull away and run the loop back
// to their stations, always by the same distance so they never meet; all of them stand whenever one is at the depot.
// Their round is for show: what they carry is written on the platforms.
import { Container, Graphics } from "pixi.js";
import type { FloorLayout, RailLayout } from "../layout/floorLayout";
import { railColour, TILE } from "./floorPalette";
import { gateSpots } from "./gates";
import { type LoopPath, loopPath } from "./loopPath";

/** Seconds the trains stand at the platforms, take to run the loop, and stand while one of them is at the depot. */
const STANDING = 40;
const RUNNING = 50;
const AT_DEPOT = 8;
const WAGON_LENGTH = 3.6 * TILE;
const ENGINE_LENGTH = 4.8 * TILE;
const CAR_WIDTH = 1.25 * TILE;
const COUPLING = 0.35 * TILE;
/** Crates along a full wagon; two abreast. */
const CRATES = 8;
/** How tight the loop's corners are: the track must be nearly straight where it crosses a wall, 3 tiles from a side of the loop. */
const LOOP_RADIUS = 4 * TILE;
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
  /** Where the track crosses the gates, along the loop, in the order of `gateSpots`. */
  private gates: number[] = [];
  /** How far the trains run from their stations before standing for the depot, shortest first. */
  private halts: number[] = [];
  /** How far the trains are from their stops, along the loop. */
  private run = 0;
  private drawnFor = "";

  constructor(layout: FloorLayout) {
    super();
    this.addChild(this.track, this.couplings, this.carLayer, this.smoke);
    this.update(layout);
  }

  /** Draws nothing on a floor without a loop. */
  update(layout: FloorLayout): void {
    const { loop, depot, rails } = layout;
    const spots = gateSpots(layout);
    const drawnFor = JSON.stringify([loop, depot, rails, spots]);
    if (drawnFor === this.drawnFor) {
      return;
    }
    this.drawnFor = drawnFor;
    this.carLayer.removeChildren().forEach((car) => car.destroy());
    this.track.clear();
    this.trains = [];
    this.gates = [];
    this.halts = [];
    if (!loop) {
      this.rest();
      return;
    }
    const left = loop.x * TILE;
    const right = (loop.x + loop.w) * TILE;
    const top = loop.y * TILE;
    const bottom = (loop.y + loop.h) * TILE;
    const radius = Math.min(LOOP_RADIUS, (right - left) / 2, (bottom - top) / 2);
    this.path = loopPath(left, top, right, bottom, radius);
    // Along the bottom the loop heads right from its first point; then up the right side, left along the top and down the left side.
    const across = right - left - 2 * radius;
    const up = bottom - top - 2 * radius;
    const arc = (Math.PI / 2) * radius;
    const along = (side: "top" | "bottom", x: number) =>
      side === "bottom" ? x - (left + radius) : across + up + 2 * arc + (right - radius - x);
    const depotAt = depot
      ? 2 * across + up + 3 * arc + Math.max(0, Math.min(up, (depot.rect.y + depot.rect.h / 2) * TILE - (top + radius)))
      : null;
    this.gates = spots.map((spot) => {
      if (spot.by === "depot") {
        return depotAt!;
      }
      const { rect } = spot.factory;
      return along(spot.by, (spot.wall === "west" ? rect.x : rect.x + rect.w) * TILE);
    });
    this.drawTrack();
    this.drawDepot(layout);

    this.trains = rails.map((rail) => this.train(rail, along));
    if (depotAt !== null) {
      const { length } = this.path;
      const halts = this.trains
        .filter((train) => train.cars.length > 0)
        .map((train) => {
          const middle = (train.cars[0]!.at + train.cars[train.cars.length - 1]!.at) / 2;
          return (((depotAt - middle) % length) + length) % length;
        });
      this.halts = [...new Set(halts)].sort((a, b) => a - b);
    }
    this.rest();
  }

  /** The cars of the train standing at a track's platforms, from its back to its front along the loop. */
  private train(rail: RailLayout, along: (side: "top" | "bottom", x: number) => number): Train {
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
  }

  /** The platform of the depot: a slab of the track bed's colour, planked, with a painted edge on the track's side. */
  private drawDepot(layout: FloorLayout): void {
    if (!layout.depot) {
      return;
    }
    const { rect } = layout.depot;
    const x = rect.x * TILE;
    const y = rect.y * TILE;
    const w = rect.w * TILE;
    const h = rect.h * TILE;
    const g = this.track;
    g.roundRect(x, y, w, h, 6).fill(railColour.bed);
    for (let plank = y + 8; plank < y + h - 8; plank += 14) {
      g.rect(x + 8, plank, w - 20, 6).fill(railColour.sleeper);
    }
    g.rect(x + w - 8, y + 4, 4, h - 8).fill(railColour.platformEdge);
  }

  /** Ballast, sleepers and the two rails, all along the loop. */
  private drawTrack(): void {
    const g = this.track;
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

  /** The trains stand, then pull away, run the loop and brake back to their stops, standing on the way for the depot. */
  animate(seconds: number): void {
    let at = (seconds % (STANDING + RUNNING + AT_DEPOT * this.halts.length)) - STANDING;
    let from = 0;
    for (let leg = 0; at >= 0 && leg <= this.halts.length; leg += 1) {
      const to = this.halts[leg] ?? this.path.length;
      const duration = (RUNNING * (to - from)) / this.path.length;
      if (at < duration) {
        const share = at / duration;
        // Slow away, fast in between, slow back in.
        const eased = share < 0.5 ? 4 * share * share * share : 1 - Math.pow(-2 * share + 2, 3) / 2;
        this.place(from + eased * (to - from), Math.min(1, 12 * share * (1 - share)));
        return;
      }
      at -= duration;
      if (leg < this.halts.length) {
        if (at < AT_DEPOT) {
          this.place(to, 0);
          return;
        }
        at -= AT_DEPOT;
      }
      from = to;
    }
    this.place(0, 0);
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

  /** How open each gate is, 0 (closed) to 1, in the order of `gateSpots`. A gate opens as a car comes near and closes behind the last one. */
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
