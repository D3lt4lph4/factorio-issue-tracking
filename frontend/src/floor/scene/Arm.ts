// The loader arm at a station's input: mounted on the floor beside the belt, it swings items from the pile into the machine while the station works.
// It rests folded when the station is starved, and rests extended over the belt, still, when the station is blocked.
import { Container, Graphics } from "pixi.js";
import type { StationLayout } from "../layout/line/lineLayout";
import { FLOOR_SHADOW_OPACITY } from "./castShadow";
import { highlightColour, machineColour, shadowColour, silhouetteAccent, TILE } from "./floorPalette";
import { silhouetteIndexOf } from "./MachineBody";

const UPPER_LENGTH = 25;
const FORE_LENGTH = 25;
/** Seconds per swing: pick, carry, place, return. */
const CYCLE_SECONDS = 2.8;
/** How long carrying takes, and returning, as a share of the cycle. */
const SWING_DURATION_SHARE = 0.35;
/** The moments of a cycle, as shares of it: the arm waits over the pile, carries, waits in the machine, returns until the cycle ends. */
const PICK_END_SHARE = 0.15;
const CARRY_END_SHARE = PICK_END_SHARE + SWING_DURATION_SHARE;
const PLACE_END_SHARE = 1 - SWING_DURATION_SHARE;
/** How far into its cycle an arm starts, by its line and its place on the floor, so that the arms do not swing in step. */
const PHASE_SHARE_PER_LINE = 0.37;
const PHASE_SHARE_PER_TILE = 0.113;
const MID_SWING_SHARE = 0.5;

/** Where the shoulder stands, in tiles, from the left side of the station and from the middle of its height, where the belt runs. */
const SHOULDER_DISTANCE_LEFT_OF_STATION = 0.55;
const SHOULDER_DISTANCE_ABOVE_BELT = 1.05;
/** In tiles from the shoulder. */
const PICK_POINT = { x: 0.25, y: SHOULDER_DISTANCE_ABOVE_BELT };
const PLACE_POINT = { x: 0.75, y: 0.95 };
/** The arm always stays this much short of fully stretched. */
const STRETCH_CLEARANCE_LENGTH = 0.5;

const BASE_RADIUS = 10;
const SHADOW_OFFSET_X = 2;
const SHADOW_OFFSET_Y = 3;
const TURNTABLE_RADIUS = 7.5;
const TURNTABLE_EDGE_THICKNESS = 2;
const BOLT_COUNT = 4;
const BOLT_DISTANCE_FROM_CENTRE = 8.6;
const BOLT_RADIUS = 1;

// Each part of the arm is a bar with round ends, its radius being half its thickness, inside a darker casing.

const UPPER_CASING_RADIUS = 4.5;
const UPPER_BAR_RADIUS = 3;
const UPPER_HIGHLIGHT_INSET_LENGTH = 2;
const UPPER_HIGHLIGHT_THICKNESS = 1.4;
const UPPER_HIGHLIGHT_OPACITY = 0.25;
const SHOULDER_JOINT_RADIUS = 3.6;
const SHOULDER_JOINT_EDGE_THICKNESS = 1;

/** An `EXTRA_LENGTH` is how much longer the drawn part is than the forearm from elbow to gripper. */
const FORE_CASING_RADIUS = 3.5;
const FORE_CASING_EXTRA_LENGTH = 6;
const FORE_BAR_LEFT = -2;
const FORE_BAR_RADIUS = 2.2;
const FORE_BAR_EXTRA_LENGTH = 3;
const ELBOW_JOINT_RADIUS = 3.4;
const ELBOW_JOINT_EDGE_THICKNESS = 1.4;

/** How much of the wrist lies over the forearm. */
const WRIST_OVERLAP_LENGTH = 1;
const WRIST_LENGTH = 4;
const WRIST_HALF_WIDTH = 5.5;
const WRIST_CORNER_RADIUS = 1.5;
/** The corners of a finger: a `DISTANCE` is beyond the end of the forearm, an `OFFSET` to the side of its axis. */
const FINGER_OUTER_ROOT_DISTANCE = 2;
const FINGER_OUTER_ROOT_OFFSET = 5.5;
const FINGER_TIP_DISTANCE = 9;
const FINGER_OUTER_TIP_OFFSET = 4;
const FINGER_INNER_TIP_OFFSET = 1.6;
const FINGER_INNER_ROOT_DISTANCE = 3;
const FINGER_INNER_ROOT_OFFSET = 2;
const FINGER_EDGE_THICKNESS = 1;

interface Pose {
  shoulderAngle: number;
  elbowAngle: number;
}

/** Two-joint reach towards (x, y) from the shoulder, the elbow bent upwards. */
function reach(x: number, y: number): Pose {
  const distance = Math.min(Math.hypot(x, y), UPPER_LENGTH + FORE_LENGTH - STRETCH_CLEARANCE_LENGTH);
  const cosElbow = (distance * distance - UPPER_LENGTH * UPPER_LENGTH - FORE_LENGTH * FORE_LENGTH) / (2 * UPPER_LENGTH * FORE_LENGTH);
  const elbowAngle = -Math.acos(Math.max(-1, Math.min(1, cosElbow)));
  const shoulderAngle = Math.atan2(y, x) - Math.atan2(FORE_LENGTH * Math.sin(elbowAngle), UPPER_LENGTH + FORE_LENGTH * Math.cos(elbowAngle));
  return { shoulderAngle, elbowAngle };
}

/** Over the pile, just before the station's input port. */
const PICK = reach(PICK_POINT.x * TILE, PICK_POINT.y * TILE);
/** Inside the machine, past its input port. */
const PLACE = reach(PLACE_POINT.x * TILE, PLACE_POINT.y * TILE);
const FOLDED: Pose = { shoulderAngle: -1.25, elbowAngle: 2.35 };

/** The curve 3s² − 2s³, which starts and ends slowly. */
function ease(share: number): number {
  return share * share * (3 - 2 * share);
}

export class Arm extends Container {
  private readonly base = new Graphics();
  private readonly upper = new Container();
  private readonly fore = new Container();
  private readonly upperBar = new Graphics();
  private readonly foreBar = new Graphics();
  private swinging = false;
  private phaseShare = 0;
  stationLayout!: StationLayout;

  constructor(stationLayout: StationLayout) {
    super();
    this.fore.position.set(UPPER_LENGTH, 0);
    this.upper.addChild(this.upperBar, this.fore);
    this.fore.addChild(this.foreBar);
    this.addChild(this.base, this.upper);
    this.update(stationLayout);
  }

  update(stationLayout: StationLayout): void {
    this.stationLayout = stationLayout;
    const { rect, station, lineIndex } = stationLayout;
    const accentColour = silhouetteAccent[silhouetteIndexOf(lineIndex)] ?? silhouetteAccent[0]!;
    this.position.set((rect.x - SHOULDER_DISTANCE_LEFT_OF_STATION) * TILE, (rect.y + rect.h / 2 - SHOULDER_DISTANCE_ABOVE_BELT) * TILE);
    this.phaseShare = (lineIndex * PHASE_SHARE_PER_LINE + rect.x * PHASE_SHARE_PER_TILE) % 1;

    this.base.clear();
    this.base.circle(SHADOW_OFFSET_X, SHADOW_OFFSET_Y, BASE_RADIUS).fill({ color: shadowColour, alpha: FLOOR_SHADOW_OPACITY });
    this.base.circle(0, 0, BASE_RADIUS).fill(machineColour.edge);
    this.base.circle(0, 0, TURNTABLE_RADIUS).fill(machineColour.bodyDark).stroke({ width: TURNTABLE_EDGE_THICKNESS, color: accentColour });
    for (let boltIndex = 0; boltIndex < BOLT_COUNT; boltIndex += 1) {
      const angle = Math.PI / 4 + (boltIndex * Math.PI) / 2;
      this.base.circle(Math.cos(angle) * BOLT_DISTANCE_FROM_CENTRE, Math.sin(angle) * BOLT_DISTANCE_FROM_CENTRE, BOLT_RADIUS).fill(machineColour.bolt);
    }
    this.upperBar.clear();
    this.upperBar
      .roundRect(-UPPER_CASING_RADIUS, -UPPER_CASING_RADIUS, UPPER_LENGTH + 2 * UPPER_CASING_RADIUS, 2 * UPPER_CASING_RADIUS, UPPER_CASING_RADIUS)
      .fill(machineColour.edge);
    this.upperBar.roundRect(-UPPER_BAR_RADIUS, -UPPER_BAR_RADIUS, UPPER_LENGTH + 2 * UPPER_BAR_RADIUS, 2 * UPPER_BAR_RADIUS, UPPER_BAR_RADIUS).fill(accentColour);
    this.upperBar
      .rect(UPPER_HIGHLIGHT_INSET_LENGTH, -UPPER_BAR_RADIUS, UPPER_LENGTH - 2 * UPPER_HIGHLIGHT_INSET_LENGTH, UPPER_HIGHLIGHT_THICKNESS)
      .fill({ color: highlightColour, alpha: UPPER_HIGHLIGHT_OPACITY });
    this.upperBar.circle(0, 0, SHOULDER_JOINT_RADIUS).fill(machineColour.rotor).stroke({ width: SHOULDER_JOINT_EDGE_THICKNESS, color: machineColour.edge });
    this.foreBar.clear();
    this.foreBar
      .roundRect(-FORE_CASING_RADIUS, -FORE_CASING_RADIUS, FORE_LENGTH + FORE_CASING_EXTRA_LENGTH, 2 * FORE_CASING_RADIUS, FORE_CASING_RADIUS)
      .fill(machineColour.edge);
    this.foreBar.roundRect(FORE_BAR_LEFT, -FORE_BAR_RADIUS, FORE_LENGTH + FORE_BAR_EXTRA_LENGTH, 2 * FORE_BAR_RADIUS, FORE_BAR_RADIUS).fill(machineColour.rotor);
    this.foreBar.circle(0, 0, ELBOW_JOINT_RADIUS).fill(machineColour.rotorHub).stroke({ width: ELBOW_JOINT_EDGE_THICKNESS, color: machineColour.rotor });
    // The gripper: a wrist and two fingers at the end of the forearm.
    this.foreBar.roundRect(FORE_LENGTH - WRIST_OVERLAP_LENGTH, -WRIST_HALF_WIDTH, WRIST_LENGTH, 2 * WRIST_HALF_WIDTH, WRIST_CORNER_RADIUS).fill(machineColour.edge);
    this.foreBar
      .poly([
        FORE_LENGTH + FINGER_OUTER_ROOT_DISTANCE, -FINGER_OUTER_ROOT_OFFSET,
        FORE_LENGTH + FINGER_TIP_DISTANCE, -FINGER_OUTER_TIP_OFFSET,
        FORE_LENGTH + FINGER_TIP_DISTANCE, -FINGER_INNER_TIP_OFFSET,
        FORE_LENGTH + FINGER_INNER_ROOT_DISTANCE, -FINGER_INNER_ROOT_OFFSET,
      ])
      .fill(machineColour.rotor)
      .stroke({ width: FINGER_EDGE_THICKNESS, color: machineColour.edge });
    this.foreBar
      .poly([
        FORE_LENGTH + FINGER_OUTER_ROOT_DISTANCE, FINGER_OUTER_ROOT_OFFSET,
        FORE_LENGTH + FINGER_TIP_DISTANCE, FINGER_OUTER_TIP_OFFSET,
        FORE_LENGTH + FINGER_TIP_DISTANCE, FINGER_INNER_TIP_OFFSET,
        FORE_LENGTH + FINGER_INNER_ROOT_DISTANCE, FINGER_INNER_ROOT_OFFSET,
      ])
      .fill(machineColour.rotor)
      .stroke({ width: FINGER_EDGE_THICKNESS, color: machineColour.edge });

    const stationState = station.station_state;
    this.swinging = (stationState === "running" || stationState === "bottleneck") && station.floor_work_items.length > 0;
    this.rest();
  }

  /** The pose at rest: extended over the belt when blocked, folded otherwise; mid-swing when working but motion is reduced. */
  rest(): void {
    const stationState = this.stationLayout.station.station_state;
    if (this.swinging) {
      this.pose(PICK, PLACE, MID_SWING_SHARE);
    } else if (stationState === "blocked") {
      this.pose(PICK, PICK, 0);
    } else {
      this.pose(FOLDED, FOLDED, 0);
    }
  }

  private pose(fromPose: Pose, toPose: Pose, share: number): void {
    this.upper.rotation = fromPose.shoulderAngle + (toPose.shoulderAngle - fromPose.shoulderAngle) * share;
    this.fore.rotation = fromPose.elbowAngle + (toPose.elbowAngle - fromPose.elbowAngle) * share;
  }

  /** `seconds` is the scene's running time. */
  animate(seconds: number): void {
    if (!this.swinging) {
      return;
    }
    const cycleShare = (seconds / CYCLE_SECONDS + this.phaseShare) % 1;
    if (cycleShare < PICK_END_SHARE) {
      this.pose(PICK, PICK, 0);
    } else if (cycleShare < CARRY_END_SHARE) {
      this.pose(PICK, PLACE, ease((cycleShare - PICK_END_SHARE) / SWING_DURATION_SHARE));
    } else if (cycleShare < PLACE_END_SHARE) {
      this.pose(PLACE, PLACE, 0);
    } else {
      this.pose(PLACE, PICK, ease((cycleShare - PLACE_END_SHARE) / SWING_DURATION_SHARE));
    }
  }
}
