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
/** Two heights nearer than this, in tiles, are the same level. */
const SAME_LEVEL_TOLERANCE = 0.01;
/** How long a tank wagon should be, as a share of an open wagon: as many are coupled in as fit best at this length. */
const TANK_WAGON_LENGTH_SHARE = 0.8;

const BALLAST_WIDTH = 64;
const SLEEPER_PITCH = 14;
const SLEEPER_LENGTH = 50;
const SLEEPER_THICKNESS = 6;
const RAIL_OFFSET_FROM_CENTRE_LINE = 16;
const RAIL_THICKNESS = 4;

const PLATFORM_CORNER_RADIUS = 6;
const PLANK_PITCH = 14;
const PLANK_THICKNESS = 6;
const PLANK_OFFSET_X = 8;
/** The part of the platform's width that a plank leaves free, both ends together. */
const WIDTH_BESIDE_PLANK = 20;
const PLANKS_END_MARGIN = 8;
const PLATFORM_EDGE_THICKNESS = 4;
const PLATFORM_EDGE_OFFSET_FROM_TRACK_SIDE = 8;
const PLATFORM_EDGE_END_GAP = 4;

const SHADOW_COLOUR = 0x000000;
const CAR_SHADOW_OFFSET_X = 4;
const CAR_SHADOW_OFFSET_Y = 5;
const CAR_SHADOW_OPACITY = 0.4;
const COUPLING_THICKNESS = 6;

/** From the car's middle to the centre of each bogie, as a share of the car's length. */
const BOGIE_DISTANCE_SHARE = 0.32;
const BOGIE_LENGTH = 30;
const BOGIE_OVERHANG_WIDTH = 4;
const BOGIE_CORNER_RADIUS = 3;
const BOGIE_COLOUR = 0x14171b;

const WAGON_CORNER_RADIUS = 5;
const WAGON_WALL_THICKNESS = 5;
const HOLD_CORNER_RADIUS = 3;
/** The ribs on the wagon's walls part it into this many equal lengths. */
const WAGON_RIB_SPACE_COUNT = 4;
const WAGON_RIB_THICKNESS = 2;

/** The part of the wagon's length that is not shared out between the rows of crates. */
const LENGTH_BESIDE_CRATE_ROWS = 16;
const FIRST_CRATE_OFFSET_X = 9;
const CRATE_GAP = 3;
const CRATE_WIDTH = 16;
const CRATE_LANE_OFFSET_FROM_CENTRE_LINE = 10;
const CRATE_CORNER_RADIUS = 2;
const CRATE_SEAM_THICKNESS = 1;
const CRATE_SEAM_COLOUR = 0x000000;
const CRATE_SEAM_OPACITY = 0.25;

const TANK_SHADOW_CORNER_RADIUS = 5;
const TANK_FRAME_INSET_WIDTH = 3;
const TANK_FRAME_CORNER_RADIUS = 4;
const TANK_INSET_WIDTH = 6;
const TANK_HIGHLIGHT_INSET_LENGTH = 12;
const TANK_HIGHLIGHT_OFFSET_Y = 10;
const TANK_HIGHLIGHT_THICKNESS = 4;
const TANK_HIGHLIGHT_CORNER_RADIUS = 2;
const TANK_HIGHLIGHT_COLOUR = 0xffffff;
const TANK_HIGHLIGHT_OPACITY = 0.22;
const TANK_HATCH_RADIUS = 5;

/** The engine is this much wider than a wagon on each side. */
const ENGINE_OVERHANG_WIDTH = 1;
const ENGINE_SHADOW_CORNER_RADIUS = 8;
/** The dark outline of the engine. The nose narrows over its last `NOSE_LENGTH`, by `NOSE_TAPER_WIDTH` on each side. */
const OUTLINE_BACK_INSET_LENGTH = 6;
const OUTLINE_NOSE_LENGTH = 26;
const OUTLINE_NOSE_TAPER_WIDTH = 14;
/** The hood inside the outline; its lengths and widths are measured from the engine's ends and sides, as the outline's are. */
const HOOD_BACK_INSET_LENGTH = 9;
const HOOD_FRONT_INSET_LENGTH = 5;
const HOOD_SIDE_INSET_WIDTH = 4;
const HOOD_NOSE_LENGTH = 28;
const HOOD_NOSE_TAPER_WIDTH = 16;
const STRIPE_THICKNESS = 6;
/** The part of the engine's length that the stripe leaves free, both ends together. */
const LENGTH_BESIDE_STRIPE = 40;
const CAB_OFFSET_X = 14;
const CAB_LENGTH = 46;
const CAB_SIDE_INSET_WIDTH = 6;
const CAB_CORNER_RADIUS = 4;
const FRONT_WINDOW_OFFSET_X = 54;
const FRONT_WINDOW_SIDE_INSET_WIDTH = 10;
const FRONT_WINDOW_THICKNESS = 4;
const REAR_WINDOW_OFFSET_X = 16;
const REAR_WINDOW_SIDE_INSET_WIDTH = 12;
const REAR_WINDOW_THICKNESS = 3;
const FAN_COUNT = 3;
const FIRST_FAN_OFFSET_X = 84;
const FAN_PITCH = 26;
const FAN_RIM_RADIUS = 9;
const FAN_RADIUS = 6;
const FAN_BLADE_THICKNESS = 1.5;
const STACK_DISTANCE_FROM_FRONT = 46;
const STACK_RIM_RADIUS = 7;
const STACK_RIM_COLOUR = 0x14171b;
const STACK_OPENING_RADIUS = 4;
const STACK_OPENING_COLOUR = 0x2a2f36;
const LAMP_OFFSET_FROM_CENTRE_LINE = 10;
const LAMP_FRONT_INSET_LENGTH = 5;
const LAMP_RADIUS = 3;

/** A run between two stops is eased by a cubic curve, one half of it speeding up and the other slowing down. */
const EASING_HALF_WAY_SHARE = 0.5;
const EASING_POWER = 3;
/** Makes the first half of the curve end where the second one starts. */
const EASING_SCALE = 4;
/** The larger, the sooner after a stop a train counts as going at full speed. */
const SPEED_SCALE = 12;

const PUFF_COUNT = 8;
const PUFF_GAP_AT_LOWEST_SPEED = 10;
const PUFF_GAP_ADDED_AT_FULL_SPEED = 34;
const FIRST_PUFF_RADIUS = 5;
const RADIUS_ADDED_PER_PUFF = 2.2;
const SMOKE_COLOUR = 0xc9d3df;
const FIRST_PUFF_OPACITY = 0.42;

interface Car {
  body: Graphics;
  /** How far ahead of the train's middle the car's centre is, along the track. */
  distanceAhead: number;
}

function bogies(g: Graphics, length: number): void {
  for (const endSide of [-1, 1]) {
    g.roundRect(endSide * length * BOGIE_DISTANCE_SHARE - BOGIE_LENGTH / 2, -CAR_WIDTH / 2 - BOGIE_OVERHANG_WIDTH, BOGIE_LENGTH, CAR_WIDTH + 2 * BOGIE_OVERHANG_WIDTH, BOGIE_CORNER_RADIUS).fill(BOGIE_COLOUR);
  }
}

/** An open wagon seen from above, centred, heading right, holding `crates` rows of crates from its back. */
function wagon(crateRowCount: number): Graphics {
  const g = new Graphics();
  const left = -WAGON_LENGTH / 2;
  const top = -CAR_WIDTH / 2;
  bogies(g, WAGON_LENGTH);
  g.roundRect(left + CAR_SHADOW_OFFSET_X, top + CAR_SHADOW_OFFSET_Y, WAGON_LENGTH, CAR_WIDTH, WAGON_CORNER_RADIUS).fill({ color: SHADOW_COLOUR, alpha: CAR_SHADOW_OPACITY });
  g.roundRect(left, top, WAGON_LENGTH, CAR_WIDTH, WAGON_CORNER_RADIUS).fill(railColour.wagon);
  g.roundRect(left + WAGON_WALL_THICKNESS, top + WAGON_WALL_THICKNESS, WAGON_LENGTH - 2 * WAGON_WALL_THICKNESS, CAR_WIDTH - 2 * WAGON_WALL_THICKNESS, HOLD_CORNER_RADIUS).fill(
    railColour.hold,
  );
  const pitch = (WAGON_LENGTH - LENGTH_BESIDE_CRATE_ROWS) / CRATE_ROW_COUNT;
  for (let index = 0; index < crateRowCount; index += 1) {
    for (const laneSide of [-1, 1]) {
      const x = left + FIRST_CRATE_OFFSET_X + index * pitch;
      const y = laneSide * CRATE_LANE_OFFSET_FROM_CENTRE_LINE - CRATE_WIDTH / 2;
      g.roundRect(x, y, pitch - CRATE_GAP, CRATE_WIDTH, CRATE_CORNER_RADIUS).fill(railColour.load);
      g.rect(x + (pitch - CRATE_GAP) / 2 - CRATE_SEAM_THICKNESS / 2, y, CRATE_SEAM_THICKNESS, CRATE_WIDTH).fill({ color: CRATE_SEAM_COLOUR, alpha: CRATE_SEAM_OPACITY });
    }
  }
  for (let ribIndex = 1; ribIndex < WAGON_RIB_SPACE_COUNT; ribIndex += 1) {
    g.rect(left + (WAGON_LENGTH * ribIndex) / WAGON_RIB_SPACE_COUNT - WAGON_RIB_THICKNESS / 2, top, WAGON_RIB_THICKNESS, WAGON_WALL_THICKNESS).fill(railColour.wagonEdge);
    g.rect(left + (WAGON_LENGTH * ribIndex) / WAGON_RIB_SPACE_COUNT - WAGON_RIB_THICKNESS / 2, top + CAR_WIDTH - WAGON_WALL_THICKNESS, WAGON_RIB_THICKNESS, WAGON_WALL_THICKNESS).fill(
      railColour.wagonEdge,
    );
  }
  return g;
}

function tankWagon(length: number): Graphics {
  const g = new Graphics();
  const left = -length / 2;
  const top = -CAR_WIDTH / 2;
  bogies(g, length);
  g.roundRect(left + CAR_SHADOW_OFFSET_X, top + CAR_SHADOW_OFFSET_Y, length, CAR_WIDTH, TANK_SHADOW_CORNER_RADIUS).fill({ color: SHADOW_COLOUR, alpha: CAR_SHADOW_OPACITY });
  g.roundRect(left, top + TANK_FRAME_INSET_WIDTH, length, CAR_WIDTH - 2 * TANK_FRAME_INSET_WIDTH, TANK_FRAME_CORNER_RADIUS).fill(railColour.wagonEdge);
  g.roundRect(left + TANK_INSET_WIDTH, top + TANK_INSET_WIDTH, length - 2 * TANK_INSET_WIDTH, CAR_WIDTH - 2 * TANK_INSET_WIDTH, (CAR_WIDTH - 2 * TANK_INSET_WIDTH) / 2).fill(
    railColour.tank,
  );
  g.roundRect(left + TANK_HIGHLIGHT_INSET_LENGTH, top + TANK_HIGHLIGHT_OFFSET_Y, length - 2 * TANK_HIGHLIGHT_INSET_LENGTH, TANK_HIGHLIGHT_THICKNESS, TANK_HIGHLIGHT_CORNER_RADIUS).fill({
    color: TANK_HIGHLIGHT_COLOUR,
    alpha: TANK_HIGHLIGHT_OPACITY,
  });
  g.circle(0, 0, TANK_HATCH_RADIUS).fill(railColour.wagonEdge);
  return g;
}

/** The exhaust stack's place ahead of the engine's centre. */
const STACK_DISTANCE_AHEAD = ENGINE_LENGTH / 2 - STACK_DISTANCE_FROM_FRONT;

/** The engine, centred, heading right: a long hood with roof fans and the exhaust stack, the cab behind it, a tapered nose with two lights. */
function engine(): Graphics {
  const g = new Graphics();
  const left = -ENGINE_LENGTH / 2;
  const right = ENGINE_LENGTH / 2;
  const top = -CAR_WIDTH / 2 - ENGINE_OVERHANG_WIDTH;
  const height = CAR_WIDTH + 2 * ENGINE_OVERHANG_WIDTH;
  bogies(g, ENGINE_LENGTH);
  g.roundRect(left + CAR_SHADOW_OFFSET_X, top + CAR_SHADOW_OFFSET_Y, ENGINE_LENGTH, height, ENGINE_SHADOW_CORNER_RADIUS).fill({ color: SHADOW_COLOUR, alpha: CAR_SHADOW_OPACITY });
  g.poly([
    left + OUTLINE_BACK_INSET_LENGTH, top,
    right - OUTLINE_NOSE_LENGTH, top,
    right, top + OUTLINE_NOSE_TAPER_WIDTH,
    right, top + height - OUTLINE_NOSE_TAPER_WIDTH,
    right - OUTLINE_NOSE_LENGTH, top + height,
    left + OUTLINE_BACK_INSET_LENGTH, top + height,
  ]).fill(railColour.engineDark);
  g.poly([
    left + HOOD_BACK_INSET_LENGTH, top + HOOD_SIDE_INSET_WIDTH,
    right - HOOD_NOSE_LENGTH, top + HOOD_SIDE_INSET_WIDTH,
    right - HOOD_FRONT_INSET_LENGTH, top + HOOD_NOSE_TAPER_WIDTH,
    right - HOOD_FRONT_INSET_LENGTH, top + height - HOOD_NOSE_TAPER_WIDTH,
    right - HOOD_NOSE_LENGTH, top + height - HOOD_SIDE_INSET_WIDTH,
    left + HOOD_BACK_INSET_LENGTH, top + height - HOOD_SIDE_INSET_WIDTH,
  ]).fill(railColour.engine);
  g.rect(left + HOOD_BACK_INSET_LENGTH, -STRIPE_THICKNESS / 2, ENGINE_LENGTH - LENGTH_BESIDE_STRIPE, STRIPE_THICKNESS).fill(railColour.stripe);
  g.roundRect(left + CAB_OFFSET_X, top + CAB_SIDE_INSET_WIDTH, CAB_LENGTH, height - 2 * CAB_SIDE_INSET_WIDTH, CAB_CORNER_RADIUS).fill(railColour.cab);
  g.rect(left + FRONT_WINDOW_OFFSET_X, top + FRONT_WINDOW_SIDE_INSET_WIDTH, FRONT_WINDOW_THICKNESS, height - 2 * FRONT_WINDOW_SIDE_INSET_WIDTH).fill(railColour.glass);
  g.rect(left + REAR_WINDOW_OFFSET_X, top + REAR_WINDOW_SIDE_INSET_WIDTH, REAR_WINDOW_THICKNESS, height - 2 * REAR_WINDOW_SIDE_INSET_WIDTH).fill(railColour.glass);
  for (let fanIndex = 0; fanIndex < FAN_COUNT; fanIndex += 1) {
    const x = left + FIRST_FAN_OFFSET_X + fanIndex * FAN_PITCH;
    g.circle(x, 0, FAN_RIM_RADIUS).fill(railColour.engineDark);
    g.circle(x, 0, FAN_RADIUS).fill(railColour.cab);
    g.rect(x - FAN_RADIUS, -FAN_BLADE_THICKNESS / 2, 2 * FAN_RADIUS, FAN_BLADE_THICKNESS).fill(railColour.engineDark);
  }
  g.circle(STACK_DISTANCE_AHEAD, 0, STACK_RIM_RADIUS).fill(STACK_RIM_COLOUR);
  g.circle(STACK_DISTANCE_AHEAD, 0, STACK_OPENING_RADIUS).fill(STACK_OPENING_COLOUR);
  for (const lampY of [-LAMP_OFFSET_FROM_CENTRE_LINE, LAMP_OFFSET_FROM_CENTRE_LINE]) {
    g.circle(right - LAMP_FRONT_INSET_LENGTH, lampY, LAMP_RADIUS).fill(railColour.lamp);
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
      return Math.abs(fromPoint.y - y) < SAME_LEVEL_TOLERANCE && Math.abs(toPoint.y - y) < SAME_LEVEL_TOLERANCE;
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
    const platformStopIndex = trackLayout.stops.findIndex((stop) => railY !== undefined && Math.abs(stop.at.y - railY) < SAME_LEVEL_TOLERANCE);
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
          const tankCount = Math.round((roomLength - COUPLING_LENGTH) / (WAGON_LENGTH * TANK_WAGON_LENGTH_SHARE + COUPLING_LENGTH));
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
      g.roundRect(x, y, width, height, PLATFORM_CORNER_RADIUS).fill(railColour.bed);
      for (let plankY = y + PLANKS_END_MARGIN; plankY < y + height - PLANKS_END_MARGIN; plankY += PLANK_PITCH) {
        g.rect(x + PLANK_OFFSET_X, plankY, width - WIDTH_BESIDE_PLANK, PLANK_THICKNESS).fill(railColour.sleeper);
      }
      g.rect(x + width - PLATFORM_EDGE_OFFSET_FROM_TRACK_SIDE, y + PLATFORM_EDGE_END_GAP, PLATFORM_EDGE_THICKNESS, height - 2 * PLATFORM_EDGE_END_GAP).fill(railColour.platformEdge);
    }
  }

  /** Ballast, sleepers and the two rails, all along a track. */
  private drawTrack(trackPath: TrackPath): void {
    const g = this.track;
    const count = Math.ceil(trackPath.length / SLEEPER_PITCH);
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
    g.stroke({ width: BALLAST_WIDTH, color: railColour.bed, join: "round" });
    for (let index = 0; index < count; index += 1) {
      const from = side((index * trackPath.length) / count, -SLEEPER_LENGTH / 2);
      const to = side((index * trackPath.length) / count, SLEEPER_LENGTH / 2);
      g.moveTo(from.x, from.y).lineTo(to.x, to.y);
    }
    g.stroke({ width: SLEEPER_THICKNESS, color: railColour.sleeper });
    for (const offset of [-RAIL_OFFSET_FROM_CENTRE_LINE, RAIL_OFFSET_FROM_CENTRE_LINE]) {
      line(offset);
      g.stroke({ width: RAIL_THICKNESS, color: railColour.rail, join: "round" });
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
          const easedShare = share < EASING_HALF_WAY_SHARE ? EASING_SCALE * share * share * share : 1 - Math.pow(-2 * share + 2, EASING_POWER) / 2;
          train.middle = fromDistance + easedShare * runs[legIndex];
          train.speed = Math.min(1, SPEED_SCALE * share * (1 - share));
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
        for (let puffIndex = 0; puffIndex < PUFF_COUNT; puffIndex += 1) {
          const pathPoint = trackPath.at(middle + stackDistanceAhead - puffIndex * (PUFF_GAP_AT_LOWEST_SPEED + PUFF_GAP_ADDED_AT_FULL_SPEED * speed));
          smoke.circle(pathPoint.x, pathPoint.y, FIRST_PUFF_RADIUS + puffIndex * RADIUS_ADDED_PER_PUFF).fill({ color: SMOKE_COLOUR, alpha: FIRST_PUFF_OPACITY * (1 - puffIndex / PUFF_COUNT) });
        }
      }
    }
    couplings.stroke({ width: COUPLING_THICKNESS, color: railColour.wagonEdge });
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
