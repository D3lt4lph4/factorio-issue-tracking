// The loader arm at a station's input: mounted on the floor beside the belt, it swings items from the pile into the machine while the station works.
// It rests folded when the station is starved, and rests extended over the belt, still, when the station is blocked.
import { Container, Graphics } from "pixi.js";
import type { StationLayout } from "../layout/line/lineLayout";
import { machineColour, silhouetteAccent, TILE } from "./floorPalette";
import { silhouetteOf } from "./MachineBody";

const UPPER = 25;
const FORE = 25;
/** Seconds per swing: pick, carry, place, return. */
const CYCLE = 2.8;

interface Pose {
  shoulder: number;
  elbow: number;
}

/** Two-joint reach towards (x, y) from the shoulder, the elbow bent upwards. */
function reach(x: number, y: number): Pose {
  const distance = Math.min(Math.hypot(x, y), UPPER + FORE - 0.5);
  const cosElbow = (distance * distance - UPPER * UPPER - FORE * FORE) / (2 * UPPER * FORE);
  const elbow = -Math.acos(Math.max(-1, Math.min(1, cosElbow)));
  const shoulder = Math.atan2(y, x) - Math.atan2(FORE * Math.sin(elbow), UPPER + FORE * Math.cos(elbow));
  return { shoulder, elbow };
}

/** Over the pile, just before the station's input port. */
const PICK = reach(0.25 * TILE, 1.05 * TILE);
/** Inside the machine, past its input port. */
const PLACE = reach(0.75 * TILE, 0.95 * TILE);
const FOLDED: Pose = { shoulder: -1.25, elbow: 2.35 };

function ease(t: number): number {
  return t * t * (3 - 2 * t);
}

export class Arm extends Container {
  private readonly base = new Graphics();
  private readonly upper = new Container();
  private readonly fore = new Container();
  private readonly upperBar = new Graphics();
  private readonly foreBar = new Graphics();
  private swinging = false;
  private phase = 0;
  layout!: StationLayout;

  constructor(layout: StationLayout) {
    super();
    this.fore.position.set(UPPER, 0);
    this.upper.addChild(this.upperBar, this.fore);
    this.fore.addChild(this.foreBar);
    this.addChild(this.base, this.upper);
    this.update(layout);
  }

  update(layout: StationLayout): void {
    this.layout = layout;
    const { rect, station, lineIndex } = layout;
    const accent = silhouetteAccent[silhouetteOf(lineIndex)] ?? silhouetteAccent[0]!;
    this.position.set((rect.x - 0.55) * TILE, (rect.y + rect.h / 2 - 1.05) * TILE);
    this.phase = (lineIndex * 0.37 + rect.x * 0.113) % 1;

    this.base.clear();
    this.base.circle(2, 3, 10).fill({ color: machineColour.shadow, alpha: 0.45 });
    this.base.circle(0, 0, 10).fill(machineColour.edge);
    this.base.circle(0, 0, 7.5).fill(machineColour.bodyDark).stroke({ width: 2, color: accent });
    for (let bolt = 0; bolt < 4; bolt += 1) {
      const angle = Math.PI / 4 + (bolt * Math.PI) / 2;
      this.base.circle(Math.cos(angle) * 8.6, Math.sin(angle) * 8.6, 1).fill(machineColour.bolt);
    }
    this.upperBar.clear();
    this.upperBar.roundRect(-4.5, -4.5, UPPER + 9, 9, 4.5).fill(machineColour.edge);
    this.upperBar.roundRect(-3, -3, UPPER + 6, 6, 3).fill(accent);
    this.upperBar.rect(2, -3, UPPER - 4, 1.4).fill({ color: 0xffffff, alpha: 0.25 });
    this.upperBar.circle(0, 0, 3.6).fill(machineColour.rotor).stroke({ width: 1, color: machineColour.edge });
    this.foreBar.clear();
    this.foreBar.roundRect(-3.5, -3.5, FORE + 6, 7, 3.5).fill(machineColour.edge);
    this.foreBar.roundRect(-2, -2.2, FORE + 3, 4.4, 2.2).fill(machineColour.rotor);
    this.foreBar.circle(0, 0, 3.4).fill(machineColour.rotorHub).stroke({ width: 1.4, color: machineColour.rotor });
    // The gripper: a wrist and two fingers at the end of the forearm.
    this.foreBar.roundRect(FORE - 1, -5.5, 4, 11, 1.5).fill(machineColour.edge);
    this.foreBar.poly([FORE + 2, -5.5, FORE + 9, -4, FORE + 9, -1.6, FORE + 3, -2]).fill(machineColour.rotor).stroke({ width: 1, color: machineColour.edge });
    this.foreBar.poly([FORE + 2, 5.5, FORE + 9, 4, FORE + 9, 1.6, FORE + 3, 2]).fill(machineColour.rotor).stroke({ width: 1, color: machineColour.edge });

    const state = station.station_state;
    this.swinging = (state === "running" || state === "bottleneck") && station.floor_items.length > 0;
    this.rest();
  }

  /** The pose at rest: extended over the belt when blocked, folded otherwise; mid-swing when working but motion is reduced. */
  rest(): void {
    const state = this.layout.station.station_state;
    if (this.swinging) {
      this.pose(PICK, PLACE, 0.5);
    } else if (state === "blocked") {
      this.pose(PICK, PICK, 0);
    } else {
      this.pose(FOLDED, FOLDED, 0);
    }
  }

  private pose(from: Pose, to: Pose, t: number): void {
    this.upper.rotation = from.shoulder + (to.shoulder - from.shoulder) * t;
    this.fore.rotation = from.elbow + (to.elbow - from.elbow) * t;
  }

  /** `seconds` is the scene's running time. */
  animate(seconds: number): void {
    if (!this.swinging) {
      return;
    }
    const u = (seconds / CYCLE + this.phase) % 1;
    if (u < 0.15) {
      this.pose(PICK, PICK, 0);
    } else if (u < 0.5) {
      this.pose(PICK, PLACE, ease((u - 0.15) / 0.35));
    } else if (u < 0.65) {
      this.pose(PLACE, PLACE, 0);
    } else {
      this.pose(PLACE, PICK, ease((u - 0.65) / 0.35));
    }
  }
}
