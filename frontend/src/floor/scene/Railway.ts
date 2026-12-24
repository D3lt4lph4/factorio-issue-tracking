// The railway: closed tracks, each linking two factories and passing through their walls by gates, and the platforms built
// beside them inside the factories.
// Each track has its train. On a track with a side under column platforms it is an engine pulling one open wagon per platform,
// filled according to what that line's train carries, with tank wagons between them; on the others, an engine and four empty
// wagons. A train stands at one stop, runs on to the other, stands, and runs on back to the first.
// Their round is for show: what they carry is written on the platforms.
import { Container, Graphics } from "pixi.js";
import type { FloorLayout } from "../layout/floorLayout";
import type { RailLayout, TrackLayout } from "../layout/trackLayout";
import { railColour, TILE } from "./floorPalette";
import { gateSpots } from "./gates";
import { type TrackPath, trackPath } from "./trackPath";

/** Seconds a train stands under the column platforms and at any other stop, and takes from one stop to the next. */
const AT_PLATFORMS = 40;
const AT_STATION = 10;
const RUNNING = 25;
const WAGON_LENGTH = 3.6 * TILE;
const ENGINE_LENGTH = 4.8 * TILE;
const CAR_WIDTH = 1.25 * TILE;
const COUPLING = 0.35 * TILE;
/** Crates along a full wagon; two abreast. */
const CRATES = 8;
/** The wagons of a train that serves no column platform. */
const FREIGHT_WAGONS = 4;
/** A gate starts opening when a car is this near, and is fully open at half of it. */
const GATE_SIGHT = 7 * TILE;

interface Car {
  body: Graphics;
  /** How far ahead of the train's middle the car's centre is, along the track. */
  ahead: number;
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
  path: TrackPath;
  /** From the back to the front. */
  cars: Car[];
  /** How far ahead of the train's middle the exhaust stack is. */
  stack: number;
  /** Where the train's middle is along the track at its first stop. */
  start: number;
  /** Seconds it stands at each of its two stops, the first one first. */
  standing: [number, number];
  /** The distance from each stop to the next one, in the direction of travel; together they make the whole track. */
  runs: [number, number];
  /** Where the train's middle is now, and how fast it goes, 0 to 1. */
  middle: number;
  speed: number;
}

/** A rail is a level side of one track: the one that serves the column platforms. */
function railOf(track: TrackLayout, rails: RailLayout[]): RailLayout | undefined {
  return rails.find((rail) => {
    const y = rail.rect.y + rail.rect.h / 2;
    return track.corners.some((from, index) => {
      const to = track.corners[(index + 1) % track.corners.length]!;
      return Math.abs(from.y - y) < 0.01 && Math.abs(to.y - y) < 0.01;
    });
  });
}

export class Railway extends Container {
  private readonly track = new Graphics();
  private readonly couplings = new Graphics();
  private readonly carLayer = new Container();
  private readonly smoke = new Graphics();
  /** One per track, in the order of `FloorLayout.tracks`. */
  private trains: Train[] = [];
  /** The track each gate is on and how far along it, in the order of `gateSpots`. */
  private gates: { track: number; along: number }[] = [];
  private drawnFor = "";

  constructor(layout: FloorLayout) {
    super();
    this.addChild(this.track, this.couplings, this.carLayer, this.smoke);
    this.update(layout);
  }

  /** Draws nothing on a floor without tracks. */
  update(layout: FloorLayout): void {
    const { tracks, stationPlatforms, rails } = layout;
    const spots = gateSpots(layout);
    const drawnFor = JSON.stringify([tracks, stationPlatforms, rails, spots]);
    if (drawnFor === this.drawnFor) {
      return;
    }
    this.drawnFor = drawnFor;
    this.carLayer.removeChildren().forEach((car) => car.destroy());
    this.track.clear();
    const paths = tracks.map((track) => trackPath(track.corners));
    paths.forEach((path) => this.drawTrack(path));
    this.drawPlatforms(layout);
    this.gates = spots.map(({ track, at }) => ({ track, along: paths[track]!.distanceOf({ x: at.x * TILE, y: at.y * TILE }) }));
    this.trains = tracks.map((track, index) => this.train(track, paths[index]!, railOf(track, rails)));
    this.rest();
  }

  /**
   * The train of a track. Its first stop is the one under the column platforms where the track has one, else the track's first.
   * With a `rail`, its wagons stand under the platforms of that rail.
   */
  private train(track: TrackLayout, path: TrackPath, rail: RailLayout | undefined): Train {
    const along = track.stops.map((stop) => path.distanceOf({ x: stop.at.x * TILE, y: stop.at.y * TILE }));
    const railY = rail && rail.rect.y + rail.rect.h / 2;
    const platforms = track.stops.findIndex((stop) => railY !== undefined && Math.abs(stop.at.y - railY) < 0.01);
    const first = Math.max(0, platforms);
    const start = along[first]!;
    const toSecond = (((along[1 - first]! - start) % path.length) + path.length) % path.length;
    const cars: Car[] = [];
    const add = (body: Graphics, ahead: number) => cars.push({ body: this.carLayer.addChild(body), ahead });
    const gap = WAGON_LENGTH / 2 + COUPLING + ENGINE_LENGTH / 2;
    let stack = 0;
    const lead = (ahead: number) => {
      add(engine(), ahead);
      stack = ahead + STACK_AHEAD;
    };
    const stops = rail?.stops ?? [];
    if (platforms >= 0 && stops.length > 0) {
      // Where the train's middle stands, and which way it travels along the rail there: 1 to the right, -1 to the left.
      const middle = track.stops[first]!.at.x * TILE;
      const heading = Math.cos(path.at(start).angle) < 0 ? -1 : 1;
      const aheadOf = (x: number) => heading * (x * TILE - middle);
      const heaviest = Math.max(1, ...stops.map((stop) => stop.loaded));
      stops.forEach((stop, index) => {
        if (index > 0) {
          // Tank wagons fill the room between two platforms' wagons, so the train is one string of close cars.
          const from = stops[index - 1]!.x * TILE + WAGON_LENGTH / 2;
          const room = stop.x * TILE - WAGON_LENGTH / 2 - from;
          const count = Math.round((room - COUPLING) / (WAGON_LENGTH * 0.8 + COUPLING));
          const length = count > 0 ? (room - (count + 1) * COUPLING) / count : 0;
          for (let tank = 0; tank < count; tank += 1) {
            add(tankWagon(length), aheadOf((from + COUPLING + tank * (length + COUPLING) + length / 2) / TILE));
          }
        }
        add(wagon(stop.loaded > 0 ? Math.max(1, Math.round((stop.loaded / heaviest) * CRATES)) : 0), aheadOf(stop.x));
      });
      // The engine leads in the direction of travel.
      lead(Math.max(...stops.map((stop) => aheadOf(stop.x))) + gap);
    } else {
      const length = FREIGHT_WAGONS * (WAGON_LENGTH + COUPLING) + ENGINE_LENGTH;
      for (let index = 0; index < FREIGHT_WAGONS; index += 1) {
        add(wagon(0), -length / 2 + WAGON_LENGTH / 2 + index * (WAGON_LENGTH + COUPLING));
      }
      lead(length / 2 - ENGINE_LENGTH / 2);
    }
    cars.sort((a, b) => a.ahead - b.ahead);
    return {
      path,
      cars,
      stack,
      start,
      standing: [platforms >= 0 ? AT_PLATFORMS : AT_STATION, AT_STATION],
      runs: [toSecond, path.length - toSecond],
      middle: start,
      speed: 0,
    };
  }

  /** The platforms built beside the tracks: slabs of the track bed's colour, planked, with a painted edge on the track's side (east). */
  private drawPlatforms(layout: FloorLayout): void {
    const g = this.track;
    for (const { rect } of layout.stationPlatforms) {
      const x = rect.x * TILE;
      const y = rect.y * TILE;
      const w = rect.w * TILE;
      const h = rect.h * TILE;
      g.roundRect(x, y, w, h, 6).fill(railColour.bed);
      for (let plank = y + 8; plank < y + h - 8; plank += 14) {
        g.rect(x + 8, plank, w - 20, 6).fill(railColour.sleeper);
      }
      g.rect(x + w - 8, y + 4, 4, h - 8).fill(railColour.platformEdge);
    }
  }

  /** Ballast, sleepers and the two rails, all along a track. */
  private drawTrack(path: TrackPath): void {
    const g = this.track;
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

  /** Each train on its own round: standing at a stop, then slow away, fast in between and slow into the other. */
  animate(seconds: number): void {
    for (const train of this.trains) {
      const { standing, runs } = train;
      let at = seconds % (standing[0] + standing[1] + 2 * RUNNING);
      let from = train.start;
      train.middle = train.start;
      train.speed = 0;
      for (const leg of [0, 1] as const) {
        if (at < standing[leg]) {
          train.middle = from;
          break;
        }
        at -= standing[leg];
        if (at < RUNNING) {
          const share = at / RUNNING;
          const eased = share < 0.5 ? 4 * share * share * share : 1 - Math.pow(-2 * share + 2, 3) / 2;
          train.middle = from + eased * runs[leg];
          train.speed = Math.min(1, 12 * share * (1 - share));
          break;
        }
        at -= RUNNING;
        from += runs[leg];
      }
    }
    this.place();
  }

  /** Every car at its place around its train's middle; a moving train stretches its exhaust behind its engine. */
  private place(): void {
    const couplings = this.couplings.clear();
    const smoke = this.smoke.clear();
    for (const { path, cars, stack, middle, speed } of this.trains) {
      let previous: { x: number; y: number } | null = null;
      for (const car of cars) {
        const point = path.at(middle + car.ahead);
        car.body.position.set(point.x, point.y);
        car.body.rotation = point.angle;
        if (previous) {
          couplings.moveTo(previous.x, previous.y).lineTo(point.x, point.y);
        }
        previous = point;
      }
      if (speed > 0) {
        for (let puff = 0; puff < 8; puff += 1) {
          const point = path.at(middle + stack - puff * (10 + 34 * speed));
          smoke.circle(point.x, point.y, 5 + puff * 2.2).fill({ color: 0xc9d3df, alpha: 0.42 * (1 - puff / 8) });
        }
      }
    }
    couplings.stroke({ width: 6, color: railColour.wagonEdge });
  }

  /** How open each gate is, 0 (closed) to 1, in the order of `gateSpots`. A gate opens as a car of its track comes near and closes behind the last one. */
  gateOpenings(): number[] {
    return this.gates.map(({ track, along }) => {
      const train = this.trains[track]!;
      const { length } = train.path;
      let nearest = Infinity;
      for (const car of train.cars) {
        const gap = (((train.middle + car.ahead - along) % length) + length) % length;
        nearest = Math.min(nearest, gap, length - gap);
      }
      return Math.max(0, Math.min(1, (GATE_SIGHT - nearest) / (GATE_SIGHT / 2)));
    });
  }

  /** Motion is off: each train stands at its first stop, no exhaust. */
  rest(): void {
    for (const train of this.trains) {
      train.middle = train.start;
      train.speed = 0;
    }
    this.place();
  }
}
