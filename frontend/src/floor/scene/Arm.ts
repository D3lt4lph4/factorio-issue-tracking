// The loader arm at a station's input: mounted on the floor beside the belt, it swings items from the pile into the machine while the station works.
// It rests folded when the station is starved, and rests extended over the belt, still, when the station is blocked.
import { Container, Graphics } from "pixi.js";
import type { StationLayout } from "../layout/line/lineLayout";
import { machineColour, silhouetteAccent, TILE } from "./floorPalette";
import { silhouetteIndexOf } from "./MachineBody";

const UPPER_LENGTH = 25;
const FORE_LENGTH = 25;
/** Seconds per swing: pick, carry, place, return. */
const CYCLE_SECONDS = 2.8;

interface Pose {
  shoulderAngle: number;
  elbowAngle: number;
}

/** Two-joint reach towards (x, y) from the shoulder, the elbow bent upwards. */
function reach(x: number, y: number): Pose {
  const distance = Math.min(Math.hypot(x, y), UPPER_LENGTH + FORE_LENGTH - 0.5);
  const cosElbow = (distance * distance - UPPER_LENGTH * UPPER_LENGTH - FORE_LENGTH * FORE_LENGTH) / (2 * UPPER_LENGTH * FORE_LENGTH);
  const elbowAngle = -Math.acos(Math.max(-1, Math.min(1, cosElbow)));
  const shoulderAngle = Math.atan2(y, x) - Math.atan2(FORE_LENGTH * Math.sin(elbowAngle), UPPER_LENGTH + FORE_LENGTH * Math.cos(elbowAngle));
  return { shoulderAngle, elbowAngle };
}

/** Over the pile, just before the station's input port. */
const PICK = reach(0.25 * TILE, 1.05 * TILE);
/** Inside the machine, past its input port. */
const PLACE = reach(0.75 * TILE, 0.95 * TILE);
const FOLDED: Pose = { shoulderAngle: -1.25, elbowAngle: 2.35 };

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
    this.position.set((rect.x - 0.55) * TILE, (rect.y + rect.h / 2 - 1.05) * TILE);
    this.phaseShare = (lineIndex * 0.37 + rect.x * 0.113) % 1;

    this.base.clear();
    this.base.circle(2, 3, 10).fill({ color: machineColour.shadow, alpha: 0.45 });
    this.base.circle(0, 0, 10).fill(machineColour.edge);
    this.base.circle(0, 0, 7.5).fill(machineColour.bodyDark).stroke({ width: 2, color: accentColour });
    for (let boltIndex = 0; boltIndex < 4; boltIndex += 1) {
      const angle = Math.PI / 4 + (boltIndex * Math.PI) / 2;
      this.base.circle(Math.cos(angle) * 8.6, Math.sin(angle) * 8.6, 1).fill(machineColour.bolt);
    }
    this.upperBar.clear();
    this.upperBar.roundRect(-4.5, -4.5, UPPER_LENGTH + 9, 9, 4.5).fill(machineColour.edge);
    this.upperBar.roundRect(-3, -3, UPPER_LENGTH + 6, 6, 3).fill(accentColour);
    this.upperBar.rect(2, -3, UPPER_LENGTH - 4, 1.4).fill({ color: 0xffffff, alpha: 0.25 });
    this.upperBar.circle(0, 0, 3.6).fill(machineColour.rotor).stroke({ width: 1, color: machineColour.edge });
    this.foreBar.clear();
    this.foreBar.roundRect(-3.5, -3.5, FORE_LENGTH + 6, 7, 3.5).fill(machineColour.edge);
    this.foreBar.roundRect(-2, -2.2, FORE_LENGTH + 3, 4.4, 2.2).fill(machineColour.rotor);
    this.foreBar.circle(0, 0, 3.4).fill(machineColour.rotorHub).stroke({ width: 1.4, color: machineColour.rotor });
    // The gripper: a wrist and two fingers at the end of the forearm.
    this.foreBar.roundRect(FORE_LENGTH - 1, -5.5, 4, 11, 1.5).fill(machineColour.edge);
    this.foreBar.poly([FORE_LENGTH + 2, -5.5, FORE_LENGTH + 9, -4, FORE_LENGTH + 9, -1.6, FORE_LENGTH + 3, -2]).fill(machineColour.rotor).stroke({ width: 1, color: machineColour.edge });
    this.foreBar.poly([FORE_LENGTH + 2, 5.5, FORE_LENGTH + 9, 4, FORE_LENGTH + 9, 1.6, FORE_LENGTH + 3, 2]).fill(machineColour.rotor).stroke({ width: 1, color: machineColour.edge });

    const stationState = station.station_state;
    this.swinging = (stationState === "running" || stationState === "bottleneck") && station.floor_items.length > 0;
    this.rest();
  }

  /** The pose at rest: extended over the belt when blocked, folded otherwise; mid-swing when working but motion is reduced. */
  rest(): void {
    const stationState = this.stationLayout.station.station_state;
    if (this.swinging) {
      this.pose(PICK, PLACE, 0.5);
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
    if (cycleShare < 0.15) {
      this.pose(PICK, PICK, 0);
    } else if (cycleShare < 0.5) {
      this.pose(PICK, PLACE, ease((cycleShare - 0.15) / 0.35));
    } else if (cycleShare < 0.65) {
      this.pose(PLACE, PLACE, 0);
    } else {
      this.pose(PLACE, PICK, ease((cycleShare - 0.65) / 0.35));
    }
  }
}
