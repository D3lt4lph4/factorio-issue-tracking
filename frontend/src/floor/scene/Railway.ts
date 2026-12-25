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
const PLATFORM_STOP_SECONDS = 40;
const STATION_STOP_SECONDS = 10;
const RUNNING_SECONDS = 25;
const WAGON_LENGTH = 3.6 * TILE;
const ENGINE_LENGTH = 4.8 * TILE;
const CAR_WIDTH = 1.25 * TILE;
const COUPLING_LENGTH = 0.35 * TILE;
/** Crates along a full wagon; two abreast. */
const CRATE_ROW_COUNT = 8;
/** The wagons of a train that serves no column platform. */
const FREIGHT_WAGON_COUNT = 4;
/** A gate starts opening when a car is this near, and is fully open at half of it. */
const GATE_SIGHT_DISTANCE = 7 * TILE;

interface Car {
  body: Graphics;
  /** How far ahead of the train's middle the car's centre is, along the track. */
  distanceAhead: number;
}

function bogies(g: Graphics, length: number): void {
  for (const endSide of [-1, 1]) {
    g.roundRect(endSide * length * 0.32 - 15, -CAR_WIDTH / 2 - 4, 30, CAR_WIDTH + 8, 3).fill(0x14171b);
  }
}

/** An open wagon seen from above, centred, heading right, holding `crates` rows of crates from its back. */
function wagon(crateRowCount: number): Graphics {
  const g = new Graphics();
  const left = -WAGON_LENGTH / 2;
  const top = -CAR_WIDTH / 2;
  bogies(g, WAGON_LENGTH);
  g.roundRect(left + 4, top + 5, WAGON_LENGTH, CAR_WIDTH, 5).fill({ color: 0x000000, alpha: 0.4 });
  g.roundRect(left, top, WAGON_LENGTH, CAR_WIDTH, 5).fill(railColour.wagon);
  g.roundRect(left + 5, top + 5, WAGON_LENGTH - 10, CAR_WIDTH - 10, 3).fill(railColour.hold);
  const pitch = (WAGON_LENGTH - 16) / CRATE_ROW_COUNT;
  for (let index = 0; index < crateRowCount; index += 1) {
    for (const laneSide of [-1, 1]) {
      const x = left + 9 + index * pitch;
      const y = laneSide * 10 - 8;
      g.roundRect(x, y, pitch - 3, 16, 2).fill(railColour.load);
      g.rect(x + (pitch - 3) / 2 - 0.5, y, 1, 16).fill({ color: 0x000000, alpha: 0.25 });
    }
  }
  for (let ribIndex = 1; ribIndex < 4; ribIndex += 1) {
    g.rect(left + (WAGON_LENGTH * ribIndex) / 4 - 1, top, 2, 5).fill(railColour.wagonEdge);
    g.rect(left + (WAGON_LENGTH * ribIndex) / 4 - 1, top + CAR_WIDTH - 5, 2, 5).fill(railColour.wagonEdge);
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
const STACK_DISTANCE_AHEAD = ENGINE_LENGTH / 2 - 46;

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
  for (let fanIndex = 0; fanIndex < 3; fanIndex += 1) {
    const x = left + 84 + fanIndex * 26;
    g.circle(x, 0, 9).fill(railColour.engineDark);
    g.circle(x, 0, 6).fill(railColour.cab);
    g.rect(x - 6, -0.75, 12, 1.5).fill(railColour.engineDark);
  }
  g.circle(STACK_DISTANCE_AHEAD, 0, 7).fill(0x14171b);
  g.circle(STACK_DISTANCE_AHEAD, 0, 4).fill(0x2a2f36);
  for (const lampY of [-10, 10]) {
    g.circle(right - 5, lampY, 3).fill(railColour.lamp);
  }
  return g;
}

interface Train {
  trackPath: TrackPath;
  /** From the back to the front. */
  cars: Car[];
  /** How far ahead of the train's middle the exhaust stack is. */
  stackDistanceAhead: number;
  /** Where the train's middle is along the track at its first stop. */
  startDistance: number;
  /** Seconds it stands at each of its two stops, the first one first. */
  standing: [number, number];
  /** The distance from each stop to the next one, in the direction of travel; together they make the whole track. */
  runs: [number, number];
  /** Where the train's middle is now, and how fast it goes, 0 to 1. */
  middle: number;
  speed: number;
}

/** A rail is a level side of one track: the one that serves the column platforms. */
function railOf(trackLayout: TrackLayout, railLayouts: RailLayout[]): RailLayout | undefined {
  return railLayouts.find((railLayout) => {
    const y = railLayout.rect.y + railLayout.rect.h / 2;
    return trackLayout.corners.some((fromPoint, index) => {
      const toPoint = trackLayout.corners[(index + 1) % trackLayout.corners.length]!;
      return Math.abs(fromPoint.y - y) < 0.01 && Math.abs(toPoint.y - y) < 0.01;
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
  private gates: { trackIndex: number; distanceAlong: number }[] = [];
  private drawnFor = "";

  constructor(floorLayout: FloorLayout) {
    super();
    this.addChild(this.track, this.couplings, this.carLayer, this.smoke);
    this.update(floorLayout);
  }

  /** Draws nothing on a floor without tracks. */
  update(floorLayout: FloorLayout): void {
    const { tracks, stationPlatforms, rails } = floorLayout;
    const railGateSpots = gateSpots(floorLayout);
    const drawnFor = JSON.stringify([tracks, stationPlatforms, rails, railGateSpots]);
    if (drawnFor === this.drawnFor) {
      return;
    }
    this.drawnFor = drawnFor;
    this.carLayer.removeChildren().forEach((car) => car.destroy());
    this.track.clear();
    const trackPaths = tracks.map((track) => trackPath(track.corners));
    trackPaths.forEach((path) => this.drawTrack(path));
    this.drawPlatforms(floorLayout);
    this.gates = railGateSpots.map(({ trackIndex, crossingPoint }) => ({ trackIndex, distanceAlong: trackPaths[trackIndex]!.distanceOf({ x: crossingPoint.x * TILE, y: crossingPoint.y * TILE }) }));
    this.trains = tracks.map((track, index) => this.train(track, trackPaths[index]!, railOf(track, rails)));
    this.rest();
  }

  /**
   * The train of a track. Its first stop is the one under the column platforms where the track has one, else the track's first.
   * With a `rail`, its wagons stand under the platforms of that rail.
   */
  private train(trackLayout: TrackLayout, trackPath: TrackPath, railLayout: RailLayout | undefined): Train {
    const stopDistances = trackLayout.stops.map((stop) => trackPath.distanceOf({ x: stop.at.x * TILE, y: stop.at.y * TILE }));
    const railY = railLayout && railLayout.rect.y + railLayout.rect.h / 2;
    const platformStopIndex = trackLayout.stops.findIndex((stop) => railY !== undefined && Math.abs(stop.at.y - railY) < 0.01);
    const firstStopIndex = Math.max(0, platformStopIndex);
    const startDistance = stopDistances[firstStopIndex]!;
    const distanceToSecond = (((stopDistances[1 - firstStopIndex]! - startDistance) % trackPath.length) + trackPath.length) % trackPath.length;
    const cars: Car[] = [];
    const add = (body: Graphics, distanceAhead: number) => cars.push({ body: this.carLayer.addChild(body), distanceAhead });
    const gap = WAGON_LENGTH / 2 + COUPLING_LENGTH + ENGINE_LENGTH / 2;
    let stackDistanceAhead = 0;
    const lead = (distanceAhead: number) => {
      add(engine(), distanceAhead);
      stackDistanceAhead = distanceAhead + STACK_DISTANCE_AHEAD;
    };
    const wagonStops = railLayout?.stops ?? [];
    if (platformStopIndex >= 0 && wagonStops.length > 0) {
      // Where the train's middle stands, and which way it travels along the rail there: 1 to the right, -1 to the left.
      const middle = trackLayout.stops[firstStopIndex]!.at.x * TILE;
      const heading = Math.cos(trackPath.at(startDistance).angle) < 0 ? -1 : 1;
      const aheadOf = (x: number) => heading * (x * TILE - middle);
      const largestLoadedCount = Math.max(1, ...wagonStops.map((stop) => stop.loaded));
      wagonStops.forEach((wagonStop, index) => {
        if (index > 0) {
          // Tank wagons fill the room between two platforms' wagons, so the train is one string of close cars.
          const fromX = wagonStops[index - 1]!.x * TILE + WAGON_LENGTH / 2;
          const roomLength = wagonStop.x * TILE - WAGON_LENGTH / 2 - fromX;
          const tankCount = Math.round((roomLength - COUPLING_LENGTH) / (WAGON_LENGTH * 0.8 + COUPLING_LENGTH));
          const tankLength = tankCount > 0 ? (roomLength - (tankCount + 1) * COUPLING_LENGTH) / tankCount : 0;
          for (let tankIndex = 0; tankIndex < tankCount; tankIndex += 1) {
            add(tankWagon(tankLength), aheadOf((fromX + COUPLING_LENGTH + tankIndex * (tankLength + COUPLING_LENGTH) + tankLength / 2) / TILE));
          }
        }
        add(wagon(wagonStop.loaded > 0 ? Math.max(1, Math.round((wagonStop.loaded / largestLoadedCount) * CRATE_ROW_COUNT)) : 0), aheadOf(wagonStop.x));
      });
      // The engine leads in the direction of travel.
      lead(Math.max(...wagonStops.map((stop) => aheadOf(stop.x))) + gap);
    } else {
      const length = FREIGHT_WAGON_COUNT * (WAGON_LENGTH + COUPLING_LENGTH) + ENGINE_LENGTH;
      for (let index = 0; index < FREIGHT_WAGON_COUNT; index += 1) {
        add(wagon(0), -length / 2 + WAGON_LENGTH / 2 + index * (WAGON_LENGTH + COUPLING_LENGTH));
      }
      lead(length / 2 - ENGINE_LENGTH / 2);
    }
    cars.sort((a, b) => a.distanceAhead - b.distanceAhead);
    return {
      trackPath,
      cars,
      stackDistanceAhead,
      startDistance,
      standing: [platformStopIndex >= 0 ? PLATFORM_STOP_SECONDS : STATION_STOP_SECONDS, STATION_STOP_SECONDS],
      runs: [distanceToSecond, trackPath.length - distanceToSecond],
      middle: startDistance,
      speed: 0,
    };
  }

  /** The platforms built beside the tracks: slabs of the track bed's colour, planked, with a painted edge on the track's side (east). */
  private drawPlatforms(floorLayout: FloorLayout): void {
    const g = this.track;
    for (const { rect } of floorLayout.stationPlatforms) {
      const x = rect.x * TILE;
      const y = rect.y * TILE;
      const width = rect.w * TILE;
      const height = rect.h * TILE;
      g.roundRect(x, y, width, height, 6).fill(railColour.bed);
      for (let plankY = y + 8; plankY < y + height - 8; plankY += 14) {
        g.rect(x + 8, plankY, width - 20, 6).fill(railColour.sleeper);
      }
      g.rect(x + width - 8, y + 4, 4, height - 8).fill(railColour.platformEdge);
    }
  }

  /** Ballast, sleepers and the two rails, all along a track. */
  private drawTrack(trackPath: TrackPath): void {
    const g = this.track;
    const count = Math.ceil(trackPath.length / 14);
    const side = (distance: number, offset: number) => {
      const pathPoint = trackPath.at(distance);
      return { x: pathPoint.x - Math.sin(pathPoint.angle) * offset, y: pathPoint.y + Math.cos(pathPoint.angle) * offset };
    };
    const line = (offset: number) => {
      const start = side(0, offset);
      g.moveTo(start.x, start.y);
      for (let index = 1; index <= count; index += 1) {
        const point = side((index * trackPath.length) / count, offset);
        g.lineTo(point.x, point.y);
      }
    };
    line(0);
    g.stroke({ width: 64, color: railColour.bed, join: "round" });
    for (let index = 0; index < count; index += 1) {
      const from = side((index * trackPath.length) / count, -25);
      const to = side((index * trackPath.length) / count, 25);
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
      let secondsIntoLeg = seconds % (standing[0] + standing[1] + 2 * RUNNING_SECONDS);
      let fromDistance = train.startDistance;
      train.middle = train.startDistance;
      train.speed = 0;
      for (const legIndex of [0, 1] as const) {
        if (secondsIntoLeg < standing[legIndex]) {
          train.middle = fromDistance;
          break;
        }
        secondsIntoLeg -= standing[legIndex];
        if (secondsIntoLeg < RUNNING_SECONDS) {
          const share = secondsIntoLeg / RUNNING_SECONDS;
          const easedShare = share < 0.5 ? 4 * share * share * share : 1 - Math.pow(-2 * share + 2, 3) / 2;
          train.middle = fromDistance + easedShare * runs[legIndex];
          train.speed = Math.min(1, 12 * share * (1 - share));
          break;
        }
        secondsIntoLeg -= RUNNING_SECONDS;
        fromDistance += runs[legIndex];
      }
    }
    this.place();
  }

  /** Every car at its place around its train's middle; a moving train stretches its exhaust behind its engine. */
  private place(): void {
    const couplings = this.couplings.clear();
    const smoke = this.smoke.clear();
    for (const { trackPath, cars, stackDistanceAhead, middle, speed } of this.trains) {
      let previous: { x: number; y: number } | null = null;
      for (const car of cars) {
        const pathPoint = trackPath.at(middle + car.distanceAhead);
        car.body.position.set(pathPoint.x, pathPoint.y);
        car.body.rotation = pathPoint.angle;
        if (previous) {
          couplings.moveTo(previous.x, previous.y).lineTo(pathPoint.x, pathPoint.y);
        }
        previous = pathPoint;
      }
      if (speed > 0) {
        for (let puffIndex = 0; puffIndex < 8; puffIndex += 1) {
          const pathPoint = trackPath.at(middle + stackDistanceAhead - puffIndex * (10 + 34 * speed));
          smoke.circle(pathPoint.x, pathPoint.y, 5 + puffIndex * 2.2).fill({ color: 0xc9d3df, alpha: 0.42 * (1 - puffIndex / 8) });
        }
      }
    }
    couplings.stroke({ width: 6, color: railColour.wagonEdge });
  }

  /** How open each gate is, 0 (closed) to 1, in the order of `gateSpots`. A gate opens as a car of its track comes near and closes behind the last one. */
  gateOpenings(): number[] {
    return this.gates.map(({ trackIndex, distanceAlong }) => {
      const train = this.trains[trackIndex]!;
      const { length } = train.trackPath;
      let nearestDistance = Infinity;
      for (const car of train.cars) {
        const gap = (((train.middle + car.distanceAhead - distanceAlong) % length) + length) % length;
        nearestDistance = Math.min(nearestDistance, gap, length - gap);
      }
      return Math.max(0, Math.min(1, (GATE_SIGHT_DISTANCE - nearestDistance) / (GATE_SIGHT_DISTANCE / 2)));
    });
  }

  /** Motion is off: each train stands at its first stop, no exhaust. */
  rest(): void {
    for (const train of this.trains) {
      train.middle = train.startDistance;
      train.speed = 0;
    }
    this.place();
  }
}
