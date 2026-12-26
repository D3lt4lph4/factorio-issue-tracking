// The railway: closed tracks, each linking two factories and passing through their walls by gates, and the platforms built
// beside them inside the factories.
// Each track has its train, made up in trainMakeup.ts. It stands at one stop, runs on to the other, stands, and runs on back to the first.
// Their round is for show: what they carry is written on the platforms.
import { Container, Graphics, type ContainerChild } from "pixi.js";
import type { FloorLayout } from "../layout/floorLayout";
import type { Point } from "../layout/geometry";
import type { TrackLayout } from "../layout/track/trackLayout";
import { cubicEasedShare } from "./cubicEasedShare";
import { highlightColour, railColour, shadowColour, TILE } from "./floorPalette";
import { type GateSpot, gateSpots } from "./gates";
import { type PathPoint, type TrackPath, trackPath } from "./trackPath";
import { TrainCarKind } from "./TrainCarKind";
import { type TrainCar, type TrainMakeup, CRATE_ROW_COUNT, ENGINE_LENGTH, trainMakeup, WAGON_LENGTH } from "./trainMakeup";

/** Seconds a train stands along the platforms of a factory of columns and at a stop where it serves none, and takes from one stop to the next. */
const PLATFORM_STOP_SECONDS: number = 40;
const STOP_SECONDS_WITHOUT_PLATFORM: number = 10;
const RUNNING_SECONDS: number = 25;
const CAR_WIDTH: number = 1.25 * TILE;
/** A gate starts opening when a car is this near, and is fully open at half of it. */
const GATE_SIGHT_DISTANCE: number = 7 * TILE;

const BALLAST_WIDTH: number = 64;
const SLEEPER_PITCH: number = 14;
const SLEEPER_LENGTH: number = 50;
const SLEEPER_THICKNESS: number = 6;
const RAIL_OFFSET_FROM_CENTRE_LINE: number = 16;
const RAIL_THICKNESS: number = 4;

const PLATFORM_CORNER_RADIUS: number = 6;
const PLANK_PITCH: number = 14;
const PLANK_THICKNESS: number = 6;
const PLANK_OFFSET_X: number = 8;
/** The part of the platform's width that a plank leaves free, both ends together. */
const WIDTH_BESIDE_PLANK: number = 20;
const PLANKS_END_MARGIN: number = 8;
const PLATFORM_EDGE_THICKNESS: number = 4;
const PLATFORM_EDGE_OFFSET_FROM_TRACK_SIDE: number = 8;
const PLATFORM_EDGE_END_GAP: number = 4;

const CAR_SHADOW_OFFSET_X: number = 4;
const CAR_SHADOW_OFFSET_Y: number = 5;
const CAR_SHADOW_OPACITY: number = 0.4;
const COUPLING_THICKNESS: number = 6;

/** From the car's middle to the centre of each bogie, as a share of the car's length. */
const BOGIE_DISTANCE_SHARE: number = 0.32;
const BOGIE_LENGTH: number = 30;
const BOGIE_OVERHANG_WIDTH: number = 4;
const BOGIE_CORNER_RADIUS: number = 3;
const BOGIE_COLOUR: number = 0x14171b;

const WAGON_CORNER_RADIUS: number = 5;
const WAGON_WALL_THICKNESS: number = 5;
const HOLD_CORNER_RADIUS: number = 3;
/** The ribs on the wagon's walls part it into this many equal lengths. */
const WAGON_RIB_SPACE_COUNT: number = 4;
const WAGON_RIB_THICKNESS: number = 2;

/** The part of the wagon's length that is not shared out between the rows of crates. */
const LENGTH_BESIDE_CRATE_ROWS: number = 16;
const FIRST_CRATE_OFFSET_X: number = 9;
const CRATE_GAP: number = 3;
const CRATE_WIDTH: number = 16;
const CRATE_LANE_OFFSET_FROM_CENTRE_LINE: number = 10;
const CRATE_CORNER_RADIUS: number = 2;
const CRATE_SEAM_THICKNESS: number = 1;
const CRATE_SEAM_COLOUR: number = 0x000000;
const CRATE_SEAM_OPACITY: number = 0.25;

const TANK_SHADOW_CORNER_RADIUS: number = 5;
const TANK_FRAME_INSET_WIDTH: number = 3;
const TANK_FRAME_CORNER_RADIUS: number = 4;
const TANK_INSET_WIDTH: number = 6;
const TANK_HIGHLIGHT_INSET_LENGTH: number = 12;
const TANK_HIGHLIGHT_OFFSET_Y: number = 10;
const TANK_HIGHLIGHT_THICKNESS: number = 4;
const TANK_HIGHLIGHT_CORNER_RADIUS: number = 2;
const TANK_HIGHLIGHT_OPACITY: number = 0.22;
const TANK_HATCH_RADIUS: number = 5;

/** The engine is this much wider than a wagon on each side. */
const ENGINE_OVERHANG_WIDTH: number = 1;
const ENGINE_SHADOW_CORNER_RADIUS: number = 8;
/** The dark outline of the engine. The nose narrows over its last `NOSE_LENGTH`, by `NOSE_TAPER_WIDTH` on each side. */
const OUTLINE_BACK_INSET_LENGTH: number = 6;
const OUTLINE_NOSE_LENGTH: number = 26;
const OUTLINE_NOSE_TAPER_WIDTH: number = 14;
/** The hood inside the outline; its lengths and widths are measured from the engine's ends and sides, as the outline's are. */
const HOOD_BACK_INSET_LENGTH: number = 9;
const HOOD_FRONT_INSET_LENGTH: number = 5;
const HOOD_SIDE_INSET_WIDTH: number = 4;
const HOOD_NOSE_LENGTH: number = 28;
const HOOD_NOSE_TAPER_WIDTH: number = 16;
const STRIPE_THICKNESS: number = 6;
/** The part of the engine's length that the stripe leaves free, both ends together. */
const LENGTH_BESIDE_STRIPE: number = 40;
const CAB_OFFSET_X: number = 14;
const CAB_LENGTH: number = 46;
const CAB_SIDE_INSET_WIDTH: number = 6;
const CAB_CORNER_RADIUS: number = 4;
const FRONT_WINDOW_OFFSET_X: number = 54;
const FRONT_WINDOW_SIDE_INSET_WIDTH: number = 10;
const FRONT_WINDOW_THICKNESS: number = 4;
const REAR_WINDOW_OFFSET_X: number = 16;
const REAR_WINDOW_SIDE_INSET_WIDTH: number = 12;
const REAR_WINDOW_THICKNESS: number = 3;
const FAN_COUNT: number = 3;
const FIRST_FAN_OFFSET_X: number = 84;
const FAN_PITCH: number = 26;
const FAN_RIM_RADIUS: number = 9;
const FAN_RADIUS: number = 6;
const FAN_BLADE_THICKNESS: number = 1.5;
const STACK_DISTANCE_FROM_FRONT: number = 46;
const STACK_RIM_RADIUS: number = 7;
const STACK_RIM_COLOUR: number = 0x14171b;
const STACK_OPENING_RADIUS: number = 4;
const STACK_OPENING_COLOUR: number = 0x2a2f36;
const LAMP_OFFSET_FROM_CENTRE_LINE: number = 10;
const LAMP_FRONT_INSET_LENGTH: number = 5;
const LAMP_RADIUS: number = 3;

/** The larger, the sooner after a stop a train counts as going at full speed. */
const SPEED_SCALE: number = 12;

const PUFF_COUNT: number = 8;
const PUFF_GAP_AT_LOWEST_SPEED: number = 10;
const PUFF_GAP_ADDED_AT_FULL_SPEED: number = 34;
const FIRST_PUFF_RADIUS: number = 5;
const RADIUS_ADDED_PER_PUFF: number = 2.2;
const SMOKE_COLOUR: number = 0xc9d3df;
const FIRST_PUFF_OPACITY: number = 0.42;

/** A gate on a track, as far along that track as it stands, in pixels. */
interface RailGate {
  trackIndex: number;
  distanceAlong: number;
}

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

/** Where the box of a car is: its top left corner, the car being centred and heading right. */
interface CarCorner {
  left: number;
  top: number;
}

function drawWagonBox(g: Graphics, { left, top }: CarCorner): void {
  g.roundRect(left + CAR_SHADOW_OFFSET_X, top + CAR_SHADOW_OFFSET_Y, WAGON_LENGTH, CAR_WIDTH, WAGON_CORNER_RADIUS).fill({ color: shadowColour, alpha: CAR_SHADOW_OPACITY });
  g.roundRect(left, top, WAGON_LENGTH, CAR_WIDTH, WAGON_CORNER_RADIUS).fill(railColour.wagon);
  g.roundRect(left + WAGON_WALL_THICKNESS, top + WAGON_WALL_THICKNESS, WAGON_LENGTH - 2 * WAGON_WALL_THICKNESS, CAR_WIDTH - 2 * WAGON_WALL_THICKNESS, HOLD_CORNER_RADIUS).fill(
    railColour.hold,
  );
}

function drawCrates(g: Graphics, { left, crateRowCount }: { left: number; crateRowCount: number }): void {
  const pitch: number = (WAGON_LENGTH - LENGTH_BESIDE_CRATE_ROWS) / CRATE_ROW_COUNT;
  for (let index: number = 0; index < crateRowCount; index += 1) {
    for (const laneSide of [-1, 1]) {
      const x: number = left + FIRST_CRATE_OFFSET_X + index * pitch;
      const y: number = laneSide * CRATE_LANE_OFFSET_FROM_CENTRE_LINE - CRATE_WIDTH / 2;
      g.roundRect(x, y, pitch - CRATE_GAP, CRATE_WIDTH, CRATE_CORNER_RADIUS).fill(railColour.load);
      g.rect(x + (pitch - CRATE_GAP) / 2 - CRATE_SEAM_THICKNESS / 2, y, CRATE_SEAM_THICKNESS, CRATE_WIDTH).fill({ color: CRATE_SEAM_COLOUR, alpha: CRATE_SEAM_OPACITY });
    }
  }
}

function drawWagonRibs(g: Graphics, { left, top }: CarCorner): void {
  for (let ribIndex: number = 1; ribIndex < WAGON_RIB_SPACE_COUNT; ribIndex += 1) {
    g.rect(left + (WAGON_LENGTH * ribIndex) / WAGON_RIB_SPACE_COUNT - WAGON_RIB_THICKNESS / 2, top, WAGON_RIB_THICKNESS, WAGON_WALL_THICKNESS).fill(railColour.wagonEdge);
    g.rect(left + (WAGON_LENGTH * ribIndex) / WAGON_RIB_SPACE_COUNT - WAGON_RIB_THICKNESS / 2, top + CAR_WIDTH - WAGON_WALL_THICKNESS, WAGON_RIB_THICKNESS, WAGON_WALL_THICKNESS).fill(
      railColour.wagonEdge,
    );
  }
}

/** An open wagon seen from above, centred, heading right, holding `crates` rows of crates from its back. */
function wagon(crateRowCount: number): Graphics {
  const g: Graphics = new Graphics();
  const carCorner: CarCorner = { left: -WAGON_LENGTH / 2, top: -CAR_WIDTH / 2 };
  bogies(g, WAGON_LENGTH);
  drawWagonBox(g, carCorner);
  drawCrates(g, { left: carCorner.left, crateRowCount });
  drawWagonRibs(g, carCorner);
  return g;
}

function drawTankFrame(g: Graphics, length: number): void {
  const left: number = -length / 2;
  const top: number = -CAR_WIDTH / 2;
  g.roundRect(left + CAR_SHADOW_OFFSET_X, top + CAR_SHADOW_OFFSET_Y, length, CAR_WIDTH, TANK_SHADOW_CORNER_RADIUS).fill({ color: shadowColour, alpha: CAR_SHADOW_OPACITY });
  g.roundRect(left, top + TANK_FRAME_INSET_WIDTH, length, CAR_WIDTH - 2 * TANK_FRAME_INSET_WIDTH, TANK_FRAME_CORNER_RADIUS).fill(railColour.wagonEdge);
}

/** The tank on the frame, with its hatch. */
function drawTank(g: Graphics, length: number): void {
  const left: number = -length / 2;
  const top: number = -CAR_WIDTH / 2;
  g.roundRect(left + TANK_INSET_WIDTH, top + TANK_INSET_WIDTH, length - 2 * TANK_INSET_WIDTH, CAR_WIDTH - 2 * TANK_INSET_WIDTH, (CAR_WIDTH - 2 * TANK_INSET_WIDTH) / 2).fill(
    railColour.tank,
  );
  g.roundRect(left + TANK_HIGHLIGHT_INSET_LENGTH, top + TANK_HIGHLIGHT_OFFSET_Y, length - 2 * TANK_HIGHLIGHT_INSET_LENGTH, TANK_HIGHLIGHT_THICKNESS, TANK_HIGHLIGHT_CORNER_RADIUS).fill({
    color: highlightColour,
    alpha: TANK_HIGHLIGHT_OPACITY,
  });
  g.circle(0, 0, TANK_HATCH_RADIUS).fill(railColour.wagonEdge);
}

function tankWagon(length: number): Graphics {
  const g: Graphics = new Graphics();
  bogies(g, length);
  drawTankFrame(g, length);
  drawTank(g, length);
  return g;
}

/** The exhaust stack's place ahead of the engine's centre. */
const STACK_DISTANCE_AHEAD: number = ENGINE_LENGTH / 2 - STACK_DISTANCE_FROM_FRONT;

/** The box of the engine: its ends along the track, its top side and its width across. */
interface EngineBox {
  left: number;
  right: number;
  top: number;
  height: number;
}

/** The engine's shadow and its dark outline with the tapered nose. */
function drawEngineFrame(g: Graphics, { left, right, top, height }: EngineBox): void {
  g.roundRect(left + CAR_SHADOW_OFFSET_X, top + CAR_SHADOW_OFFSET_Y, ENGINE_LENGTH, height, ENGINE_SHADOW_CORNER_RADIUS).fill({ color: shadowColour, alpha: CAR_SHADOW_OPACITY });
  g.poly([
    left + OUTLINE_BACK_INSET_LENGTH, top,
    right - OUTLINE_NOSE_LENGTH, top,
    right, top + OUTLINE_NOSE_TAPER_WIDTH,
    right, top + height - OUTLINE_NOSE_TAPER_WIDTH,
    right - OUTLINE_NOSE_LENGTH, top + height,
    left + OUTLINE_BACK_INSET_LENGTH, top + height,
  ]).fill(railColour.engineDark);
}

/** The long hood and the stripe along it. */
function drawHood(g: Graphics, { left, right, top, height }: EngineBox): void {
  g.poly([
    left + HOOD_BACK_INSET_LENGTH, top + HOOD_SIDE_INSET_WIDTH,
    right - HOOD_NOSE_LENGTH, top + HOOD_SIDE_INSET_WIDTH,
    right - HOOD_FRONT_INSET_LENGTH, top + HOOD_NOSE_TAPER_WIDTH,
    right - HOOD_FRONT_INSET_LENGTH, top + height - HOOD_NOSE_TAPER_WIDTH,
    right - HOOD_NOSE_LENGTH, top + height - HOOD_SIDE_INSET_WIDTH,
    left + HOOD_BACK_INSET_LENGTH, top + height - HOOD_SIDE_INSET_WIDTH,
  ]).fill(railColour.engine);
  g.rect(left + HOOD_BACK_INSET_LENGTH, -STRIPE_THICKNESS / 2, ENGINE_LENGTH - LENGTH_BESIDE_STRIPE, STRIPE_THICKNESS).fill(railColour.stripe);
}

/** The cab with its windows. */
function drawCab(g: Graphics, { left, top, height }: EngineBox): void {
  g.roundRect(left + CAB_OFFSET_X, top + CAB_SIDE_INSET_WIDTH, CAB_LENGTH, height - 2 * CAB_SIDE_INSET_WIDTH, CAB_CORNER_RADIUS).fill(railColour.cab);
  g.rect(left + FRONT_WINDOW_OFFSET_X, top + FRONT_WINDOW_SIDE_INSET_WIDTH, FRONT_WINDOW_THICKNESS, height - 2 * FRONT_WINDOW_SIDE_INSET_WIDTH).fill(railColour.glass);
  g.rect(left + REAR_WINDOW_OFFSET_X, top + REAR_WINDOW_SIDE_INSET_WIDTH, REAR_WINDOW_THICKNESS, height - 2 * REAR_WINDOW_SIDE_INSET_WIDTH).fill(railColour.glass);
}

function drawRoofFans(g: Graphics, { left }: EngineBox): void {
  for (let fanIndex: number = 0; fanIndex < FAN_COUNT; fanIndex += 1) {
    const x: number = left + FIRST_FAN_OFFSET_X + fanIndex * FAN_PITCH;
    g.circle(x, 0, FAN_RIM_RADIUS).fill(railColour.engineDark);
    g.circle(x, 0, FAN_RADIUS).fill(railColour.cab);
    g.rect(x - FAN_RADIUS, -FAN_BLADE_THICKNESS / 2, 2 * FAN_RADIUS, FAN_BLADE_THICKNESS).fill(railColour.engineDark);
  }
}

function drawExhaustStack(g: Graphics): void {
  g.circle(STACK_DISTANCE_AHEAD, 0, STACK_RIM_RADIUS).fill(STACK_RIM_COLOUR);
  g.circle(STACK_DISTANCE_AHEAD, 0, STACK_OPENING_RADIUS).fill(STACK_OPENING_COLOUR);
}

function drawNoseLights(g: Graphics, { right }: EngineBox): void {
  for (const lampY of [-LAMP_OFFSET_FROM_CENTRE_LINE, LAMP_OFFSET_FROM_CENTRE_LINE]) {
    g.circle(right - LAMP_FRONT_INSET_LENGTH, lampY, LAMP_RADIUS).fill(railColour.lamp);
  }
}

/** The engine, centred, heading right: a long hood with roof fans and the exhaust stack, the cab behind it, a tapered nose with two lights. */
function engine(): Graphics {
  const g: Graphics = new Graphics();
  const engineBox: EngineBox = { left: -ENGINE_LENGTH / 2, right: ENGINE_LENGTH / 2, top: -CAR_WIDTH / 2 - ENGINE_OVERHANG_WIDTH, height: CAR_WIDTH + 2 * ENGINE_OVERHANG_WIDTH };
  bogies(g, ENGINE_LENGTH);
  drawEngineFrame(g, engineBox);
  drawHood(g, engineBox);
  drawCab(g, engineBox);
  drawRoofFans(g, engineBox);
  drawExhaustStack(g);
  drawNoseLights(g, engineBox);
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
  standingSeconds: [number, number];
  /** The distance from each stop to the next one, in the direction of travel; together they make the whole track. */
  runDistances: [number, number];
  /** Where the train's middle is now, and how fast it goes, 0 to 1. */
  middleDistance: number;
  speed: number;
}

function drawnCar(trainCar: TrainCar): Graphics {
  switch (trainCar.kind) {
    case TrainCarKind.Engine:
      return engine();
    case TrainCarKind.Wagon:
      return wagon(trainCar.crateRowCount);
    case TrainCarKind.TankWagon:
      return tankWagon(trainCar.length);
  }
}

/** The point of a track `offset` to the right of its centre line, `distance` along it. */
function pointBesideTrack(trackPath: TrackPath, distance: number, offsetFromCentreLine: number): Point {
  const pathPoint: PathPoint = trackPath.at(distance);
  return { x: pathPoint.x - Math.sin(pathPoint.angle) * offsetFromCentreLine, y: pathPoint.y + Math.cos(pathPoint.angle) * offsetFromCentreLine };
}

/** As many as fit along the track at about their pitch: the track is drawn in as many steps. */
function sleeperCount({ length }: TrackPath): number {
  return Math.ceil(length / SLEEPER_PITCH);
}

function placeCars({ trackPath, cars, middleDistance }: Train, couplings: Graphics): void {
  let previousPoint: Point | null = null;
  for (const car of cars) {
    const pathPoint: PathPoint = trackPath.at(middleDistance + car.distanceAhead);
    car.body.position.set(pathPoint.x, pathPoint.y);
    car.body.rotation = pathPoint.angle;
    if (previousPoint) {
      couplings.moveTo(previousPoint.x, previousPoint.y).lineTo(pathPoint.x, pathPoint.y);
    }
    previousPoint = pathPoint;
  }
}

/** Puffs trailing from the stack, further apart the faster the train. */
function drawExhaust({ trackPath, stackDistanceAhead, middleDistance, speed }: Train, smoke: Graphics): void {
  for (let puffIndex: number = 0; puffIndex < PUFF_COUNT; puffIndex += 1) {
    const pathPoint: PathPoint = trackPath.at(middleDistance + stackDistanceAhead - puffIndex * (PUFF_GAP_AT_LOWEST_SPEED + PUFF_GAP_ADDED_AT_FULL_SPEED * speed));
    smoke.circle(pathPoint.x, pathPoint.y, FIRST_PUFF_RADIUS + puffIndex * RADIUS_ADDED_PER_PUFF).fill({ color: SMOKE_COLOUR, alpha: FIRST_PUFF_OPACITY * (1 - puffIndex / PUFF_COUNT) });
  }
}

export class Railway extends Container {
  private readonly track: Graphics = new Graphics();
  private readonly couplings: Graphics = new Graphics();
  private readonly carLayer: Container = new Container();
  private readonly smoke: Graphics = new Graphics();
  /** One per track, in the order of `FloorLayout.tracks`. */
  private trains: Train[] = [];
  /** The track each gate is on and how far along it, in the order of `gateSpots`. */
  private railGates: RailGate[] = [];
  private drawnTracksKey: string = "";

  constructor(floorLayout: FloorLayout) {
    super();
    this.addChild(this.track, this.couplings, this.carLayer, this.smoke);
    this.update(floorLayout);
  }

  /** Draws nothing on a floor without tracks. */
  update(floorLayout: FloorLayout): void {
    const { tracks, yardPlatforms }: FloorLayout = floorLayout;
    const railGateSpots: GateSpot[] = gateSpots(floorLayout);
    const drawnTracksKey: string = JSON.stringify([tracks, yardPlatforms, railGateSpots]);
    if (drawnTracksKey === this.drawnTracksKey) {
      return;
    }
    this.drawnTracksKey = drawnTracksKey;
    this.carLayer.removeChildren().forEach((car: ContainerChild): void => car.destroy());
    this.track.clear();
    const trackPaths: TrackPath[] = tracks.map((track: TrackLayout): TrackPath => trackPath(track.corners));
    this.drawTracks(trackPaths);
    this.drawPlatforms(floorLayout);
    this.railGates = railGateSpots.map(({ trackIndex, crossingPoint }: GateSpot): RailGate => ({ trackIndex, distanceAlong: trackPaths[trackIndex]!.distanceOf({ x: crossingPoint.x * TILE, y: crossingPoint.y * TILE }) }));
    this.trains = tracks.map((track: TrackLayout, index: number): Train => this.train(track, trackPaths[index]!));
    this.rest();
  }

  private train(trackLayout: TrackLayout, trackPath: TrackPath): Train {
    const { trainCars, stopDistances, servesPlatforms }: TrainMakeup = trainMakeup(trackLayout, trackPath);
    const [startDistance, secondStopDistance]: [number, number] = stopDistances;
    const distanceToSecondStop: number = (((secondStopDistance - startDistance) % trackPath.length) + trackPath.length) % trackPath.length;
    const engineTrainCar: TrainCar = trainCars.find(({ kind }: TrainCar): boolean => kind === TrainCarKind.Engine)!;
    return {
      trackPath,
      cars: trainCars.map((trainCar: TrainCar): Car => ({ body: this.carLayer.addChild(drawnCar(trainCar)), distanceAhead: trainCar.distanceAhead })),
      stackDistanceAhead: engineTrainCar.distanceAhead + STACK_DISTANCE_AHEAD,
      startDistance,
      standingSeconds: [servesPlatforms[0] ? PLATFORM_STOP_SECONDS : STOP_SECONDS_WITHOUT_PLATFORM, servesPlatforms[1] ? PLATFORM_STOP_SECONDS : STOP_SECONDS_WITHOUT_PLATFORM],
      runDistances: [distanceToSecondStop, trackPath.length - distanceToSecondStop],
      middleDistance: startDistance,
      speed: 0,
    };
  }

  /** The platforms built beside the tracks: slabs of the track bed's colour, planked, with a painted edge on the track's side (east). */
  private drawPlatforms(floorLayout: FloorLayout): void {
    const g: Graphics = this.track;
    for (const { rect } of floorLayout.yardPlatforms) {
      const x: number = rect.x * TILE;
      const y: number = rect.y * TILE;
      const width: number = rect.w * TILE;
      const height: number = rect.h * TILE;
      g.roundRect(x, y, width, height, PLATFORM_CORNER_RADIUS).fill(railColour.bed);
      for (let plankY: number = y + PLANKS_END_MARGIN; plankY < y + height - PLANKS_END_MARGIN; plankY += PLANK_PITCH) {
        g.rect(x + PLANK_OFFSET_X, plankY, width - WIDTH_BESIDE_PLANK, PLANK_THICKNESS).fill(railColour.sleeper);
      }
      g.rect(x + width - PLATFORM_EDGE_OFFSET_FROM_TRACK_SIDE, y + PLATFORM_EDGE_END_GAP, PLATFORM_EDGE_THICKNESS, height - 2 * PLATFORM_EDGE_END_GAP).fill(railColour.platformEdge);
    }
  }

  /** The ballast of all the tracks, then all their sleepers, then all their rails: where two tracks cross, the rails of both are seen. */
  private drawTracks(trackPaths: TrackPath[]): void {
    this.drawBallast(trackPaths);
    this.drawSleepers(trackPaths);
    this.drawRails(trackPaths);
  }

  private drawBallast(trackPaths: TrackPath[]): void {
    const g: Graphics = this.track;
    for (const trackPath of trackPaths) {
      this.lineBesideTrack(trackPath, 0);
      g.stroke({ width: BALLAST_WIDTH, color: railColour.bed, join: "round" });
    }
  }

  private drawSleepers(trackPaths: TrackPath[]): void {
    const g: Graphics = this.track;
    for (const trackPath of trackPaths) {
      const trackSleeperCount: number = sleeperCount(trackPath);
      for (let index: number = 0; index < trackSleeperCount; index += 1) {
        const distance: number = (index * trackPath.length) / trackSleeperCount;
        const fromPoint: Point = pointBesideTrack(trackPath, distance, -SLEEPER_LENGTH / 2);
        const toPoint: Point = pointBesideTrack(trackPath, distance, SLEEPER_LENGTH / 2);
        g.moveTo(fromPoint.x, fromPoint.y).lineTo(toPoint.x, toPoint.y);
      }
      g.stroke({ width: SLEEPER_THICKNESS, color: railColour.sleeper });
    }
  }

  private drawRails(trackPaths: TrackPath[]): void {
    const g: Graphics = this.track;
    for (const trackPath of trackPaths) {
      for (const offsetFromCentreLine of [-RAIL_OFFSET_FROM_CENTRE_LINE, RAIL_OFFSET_FROM_CENTRE_LINE]) {
        this.lineBesideTrack(trackPath, offsetFromCentreLine);
        g.stroke({ width: RAIL_THICKNESS, color: railColour.rail, join: "round" });
      }
    }
  }

  /** A line all along a track, `offset` to the right of its centre line, left for the caller to paint. */
  private lineBesideTrack(trackPath: TrackPath, offsetFromCentreLine: number): void {
    const trackSleeperCount: number = sleeperCount(trackPath);
    const startPoint: Point = pointBesideTrack(trackPath, 0, offsetFromCentreLine);
    this.track.moveTo(startPoint.x, startPoint.y);
    for (let index: number = 1; index <= trackSleeperCount; index += 1) {
      const point: Point = pointBesideTrack(trackPath, (index * trackPath.length) / trackSleeperCount, offsetFromCentreLine);
      this.track.lineTo(point.x, point.y);
    }
  }

  /** Each train on its own round: standing at a stop, then slow away, fast in between and slow into the other. */
  animate(seconds: number): void {
    for (const train of this.trains) {
      const { standingSeconds, runDistances }: Train = train;
      let secondsIntoLeg: number = seconds % (standingSeconds[0] + standingSeconds[1] + 2 * RUNNING_SECONDS);
      let fromDistance: number = train.startDistance;
      train.middleDistance = train.startDistance;
      train.speed = 0;
      for (const legIndex of [0, 1] as const) {
        if (secondsIntoLeg < standingSeconds[legIndex]) {
          train.middleDistance = fromDistance;
          break;
        }
        secondsIntoLeg -= standingSeconds[legIndex];
        if (secondsIntoLeg < RUNNING_SECONDS) {
          const share: number = secondsIntoLeg / RUNNING_SECONDS;
          const easedShare: number = cubicEasedShare(share);
          train.middleDistance = fromDistance + easedShare * runDistances[legIndex];
          train.speed = Math.min(1, SPEED_SCALE * share * (1 - share));
          break;
        }
        secondsIntoLeg -= RUNNING_SECONDS;
        fromDistance += runDistances[legIndex];
      }
    }
    this.place();
  }

  /** Every car at its place around its train's middle; a moving train stretches its exhaust behind its engine. */
  private place(): void {
    const couplings: Graphics = this.couplings.clear();
    const smoke: Graphics = this.smoke.clear();
    for (const train of this.trains) {
      placeCars(train, couplings);
      if (train.speed > 0) {
        drawExhaust(train, smoke);
      }
    }
    couplings.stroke({ width: COUPLING_THICKNESS, color: railColour.wagonEdge });
  }

  /** How open each gate is, 0 (closed) to 1, in the order of `gateSpots`. A gate opens as a car of its track comes near and closes behind the last one. */
  gateOpenings(): number[] {
    return this.railGates.map(({ trackIndex, distanceAlong }: RailGate): number => {
      const train: Train = this.trains[trackIndex]!;
      const { length }: TrackPath = train.trackPath;
      let nearestDistance: number = Infinity;
      for (const car of train.cars) {
        const gap: number = (((train.middleDistance + car.distanceAhead - distanceAlong) % length) + length) % length;
        nearestDistance = Math.min(nearestDistance, gap, length - gap);
      }
      return Math.max(0, Math.min(1, (GATE_SIGHT_DISTANCE - nearestDistance) / (GATE_SIGHT_DISTANCE / 2)));
    });
  }

  /** Motion is off: each train stands at its first stop, no exhaust. */
  rest(): void {
    for (const train of this.trains) {
      train.middleDistance = train.startDistance;
      train.speed = 0;
    }
    this.place();
  }
}
