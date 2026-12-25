// The floor's defence, for show only: a wall around each factory with its gates for the railway, gun turrets on the margin
// inside the walls, and biters that come out of the dark,
// run at a turret and are shot down before or as they reach it. It reads nothing from the work items and nobody can tap it:
// it must stay a decoration, and never carry a figure.
import { Container, Graphics } from "pixi.js";
import type { FloorLayout } from "../layout/floorLayout";
import { defenceColour, TILE } from "./floorPalette";
import { type GateSpot, gateSpots } from "./gates";

/** Tiles between two turrets along an edge. */
const TURRET_DISTANCE = 9;
/** Tiles of bare ground shown around the floor so the fights are in view. */
export const DEFENCE_APRON_WIDTH = 6.5;
/** The wall's thickness, and the opening of a gate, in pixels. */
const WALL_THICKNESS = 14;
const GATE_LENGTH = 2.6 * TILE;
/** No turret stands nearer than this to a gate, in tiles: it would be on the track. */
const GATE_CLEARANCE = 2;
const SHOOTING_DISTANCE = 4.2 * TILE;
const REACH_DISTANCE = 0.75 * TILE;
const SHOT_SECONDS = 0.14;
const TRACER_SECONDS = 0.07;
const CORPSE_SECONDS = 4;
const TURN_PER_SECOND = 9;
/** A turret fires once its gun points this near to its biter, in radians. */
const AIM_TOLERANCE_ANGLE = 0.3;
/** From the centre of the gun to the middle of the flash of its shot. */
const FLASH_DISTANCE = 22;
/** From the floor's edge to the centre of a turret, in tiles. */
const TURRET_INSET_DISTANCE = 0.5;

const SHADOW_COLOUR = 0x000000;

const WALL_SHADOW_OFFSET_X = 3;
const WALL_SHADOW_OFFSET_Y = 4;
const WALL_SHADOW_OPACITY = 0.4;
const WALL_HIGHLIGHT_THICKNESS = 3;
const WALL_JOINT_THICKNESS = 1;
const WALL_JOINT_COLOUR = 0x000000;
const WALL_JOINT_OPACITY = 0.3;

const GATE_POST_LENGTH = 8;
/** A post stands out of the wall by this much on each side. */
const GATE_POST_OVERHANG_WIDTH = 3;
const GATE_LEAF_INSET_WIDTH = 2;
const GATE_LEAF_EDGE_LENGTH = 3;
/** Of an opening gate, a leaf shorter than this is no longer drawn. */
const SHORTEST_GATE_LEAF_LENGTH = 1;

const TURRET_RING_RADIUS = 15;
const TURRET_BASE_RADIUS = 12.5;
const TURRET_SHADOW_OFFSET_X = 2;
const TURRET_SHADOW_OFFSET_Y = 3;
const TURRET_SHADOW_OPACITY = 0.4;

/** The gun is drawn pointing east, around its own centre: offsets along it are x, and its two barrels lie on either side of its axis. */
const BARREL_OFFSET_X = 4;
const BARREL_LENGTH = 15;
const BARREL_THICKNESS = 3;
const BARREL_GAP_FROM_AXIS = 2;
const MUZZLE_OFFSET_X = 17;
const MUZZLE_LENGTH = 3;
const MUZZLE_THICKNESS = 4;
const MUZZLE_GAP_FROM_AXIS = 1.5;
const GUN_BODY_BACK_DISTANCE = 9;
const GUN_BODY_LENGTH = 16;
const GUN_BODY_WIDTH = 16;
const GUN_BODY_CORNER_RADIUS = 4;
const HATCH_BACK_DISTANCE = 6;
const HATCH_LENGTH = 8;
const HATCH_WIDTH = 10;
const HATCH_CORNER_RADIUS = 2;

const FIRST_WAVE_DELAY_SECONDS = 1;
const SHORTEST_WAVE_DELAY_SECONDS = 0.2;
const RANDOM_WAVE_DELAY_SECONDS = 0.7;
/** No wave is sent while there are this many biters for each turret, the dead ones included. */
const BITER_COUNT_LIMIT_PER_TURRET = 8;
/** A wave has at least the smallest count; chance adds up to one less than the random count. */
const SMALLEST_WAVE_BITER_COUNT = 3;
const RANDOM_WAVE_BITER_COUNT = 6;
/** Where a wave starts, in tiles: how far out from its turret, and over what width beside it and around the wave's middle. */
const SHORTEST_WAVE_DISTANCE = 7;
const RANDOM_WAVE_DISTANCE = 3;
const WAVE_START_WIDTH = 8;
const WAVE_SCATTER_WIDTH = 4;

/** A biter's size is a scale: 1 is the size its radius is given for. */
const SMALLEST_BITER_SCALE = 0.7;
const RANDOM_BITER_SCALE = 0.7;
/** Tiles per second. */
const SLOWEST_BITER_SPEED = 1.6;
const RANDOM_BITER_SPEED = 1.6;
/** The number of shots a biter takes: a fixed part, and what its size adds. */
const BASE_SHOT_COUNT = 1;
const SHOT_COUNT_PER_BITER_SCALE = 3;
/** The biters' legs do not swing in step: each starts at a random angle below this one. */
const RANDOM_STRIDE_ANGLE = 6;
const STRIDE_ANGLE_PER_SECOND = 14;
/** A running biter weaves: how far it turns aside, and how fast compared with its legs. */
const WEAVE_ANGLE = 0.35;
const WEAVE_TO_STRIDE_RATIO = 0.35;

/** After a pause of the page, the fight goes on as if no more than this had passed. */
const LONGEST_FRAME_MILLISECONDS = 100;
const MILLISECONDS_PER_SECOND = 1000;

const BITER_RADIUS = 9;

/** The parts of a biter, alive or dead, are measured as shares of its radius. */
const CORPSE_FADE_SECONDS = 1.5;
const CORPSE_OPACITY = 0.8;
const CORPSE_RADIUS_SHARE = 0.8;
/** The blood's opacity, as a share of the corpse's. */
const BLOOD_OPACITY_SHARE = 0.7;
const BLOOD_POOL_RADIUS_SHARE = 1.5;
const BLOOD_SPLASH_OFFSET_X_SHARE = 0.9;
const BLOOD_SPLASH_OFFSET_Y_SHARE = 0.5;
const BLOOD_SPLASH_RADIUS_SHARE = 0.6;

const LEG_PAIR_GAP_SHARE = 0.55;
const LEG_REACH_SHARE = 1.5;
const LEG_SWING_DISTANCE_SHARE = 0.35;
/** How far each pair of legs is in its stride ahead of the pair behind it. */
const LEG_PAIR_STRIDE_ANGLE = 2;
const LEG_THICKNESS = 1.6;
const ABDOMEN_DISTANCE_SHARE = 0.9;
const ABDOMEN_RADIUS_SHARE = 0.75;
const BODY_RADIUS_SHARE = 0.85;
const HEAD_DISTANCE_SHARE = 0.95;
const HEAD_RADIUS_SHARE = 0.55;
/** A mandible runs from its root on the head to its tip: how far each is ahead of the body's centre, and to the side of its axis. */
const MANDIBLE_ROOT_DISTANCE_SHARE = 1.3;
const MANDIBLE_ROOT_SIDE_OFFSET_SHARE = 0.35;
const MANDIBLE_TIP_DISTANCE_SHARE = 1.85;
const MANDIBLE_TIP_SIDE_OFFSET_SHARE = 0.12;
const MANDIBLE_THICKNESS = 1.6;

/** The shots at a biter end anywhere in a square of this width around its centre. */
const SHOT_SCATTER_WIDTH = 6;
const TRACER_THICKNESS = 1.5;
const TRACER_OPACITY = 0.9;
const IMPACT_RADIUS = 2.5;
const IMPACT_OPACITY = 0.9;
const FLASH_RADIUS = 5;
const FLASH_OPACITY = 0.85;

/** A gate as it is drawn: its centre along its wall and the outer or inner edge it starts from across it, in pixels. */
interface Gate {
  /** True in a north or south wall, where "along" is x. */
  level: boolean;
  along: number;
  across: number;
}

/** A rectangle given along and across a wall. */
function inWall(
  g: Graphics,
  level: boolean,
  { along, across, length, thickness }: { along: number; across: number; length: number; thickness: number },
): Graphics {
  return level ? g.rect(along, across, length, thickness) : g.rect(across, along, thickness, length);
}

/** The gate of a spot: across its wall it starts at the left or top edge of the wall. */
function gateOf({ factoryLayout, wall, crossingPoint }: GateSpot): Gate {
  const { x, y, w, h } = factoryLayout.rect;
  const level = wall === "north" || wall === "south";
  const across = { north: y * TILE - WALL_THICKNESS, south: (y + h) * TILE, west: x * TILE - WALL_THICKNESS, east: (x + w) * TILE }[wall];
  return { level, along: (level ? crossingPoint.x : crossingPoint.y) * TILE, across };
}

interface Turret {
  x: number;
  y: number;
  /** Unit vector pointing away from the floor: where its biters come from. */
  outX: number;
  outY: number;
  gun: Graphics;
  cooldownSeconds: number;
  flashSeconds: number;
}

interface Biter {
  x: number;
  y: number;
  headingAngle: number;
  size: number;
  speed: number;
  health: number;
  targetTurret: Turret;
  dead: boolean;
  /** Seconds its remains stay on the ground once shot. */
  corpseSeconds: number;
  strideAngle: number;
}

interface Tracer {
  fromX: number;
  fromY: number;
  toX: number;
  toY: number;
  secondsLeft: number;
}

function turretSpots(width: number, height: number): { x: number; y: number; outX: number; outY: number }[] {
  const spots: { x: number; y: number; outX: number; outY: number }[] = [];
  const acrossCount = Math.max(1, Math.round(width / TURRET_DISTANCE));
  for (let index = 0; index <= acrossCount; index += 1) {
    const x = TURRET_INSET_DISTANCE + (index / acrossCount) * (width - 2 * TURRET_INSET_DISTANCE);
    spots.push({ x, y: TURRET_INSET_DISTANCE, outX: 0, outY: -1 }, { x, y: height - TURRET_INSET_DISTANCE, outX: 0, outY: 1 });
  }
  const downCount = Math.max(1, Math.round(height / TURRET_DISTANCE));
  for (let index = 1; index < downCount; index += 1) {
    const y = TURRET_INSET_DISTANCE + (index / downCount) * (height - 2 * TURRET_INSET_DISTANCE);
    spots.push({ x: TURRET_INSET_DISTANCE, y, outX: -1, outY: 0 }, { x: width - TURRET_INSET_DISTANCE, y, outX: 1, outY: 0 });
  }
  return spots;
}

function drawGun(): Graphics {
  const g = new Graphics();
  g.rect(BARREL_OFFSET_X, -(BARREL_GAP_FROM_AXIS + BARREL_THICKNESS), BARREL_LENGTH, BARREL_THICKNESS).fill(defenceColour.barrel);
  g.rect(BARREL_OFFSET_X, BARREL_GAP_FROM_AXIS, BARREL_LENGTH, BARREL_THICKNESS).fill(defenceColour.barrel);
  g.rect(MUZZLE_OFFSET_X, -(MUZZLE_GAP_FROM_AXIS + MUZZLE_THICKNESS), MUZZLE_LENGTH, MUZZLE_THICKNESS).fill(defenceColour.ring);
  g.rect(MUZZLE_OFFSET_X, MUZZLE_GAP_FROM_AXIS, MUZZLE_LENGTH, MUZZLE_THICKNESS).fill(defenceColour.ring);
  g.roundRect(-GUN_BODY_BACK_DISTANCE, -GUN_BODY_WIDTH / 2, GUN_BODY_LENGTH, GUN_BODY_WIDTH, GUN_BODY_CORNER_RADIUS).fill(defenceColour.gun);
  g.roundRect(-HATCH_BACK_DISTANCE, -HATCH_WIDTH / 2, HATCH_LENGTH, HATCH_WIDTH, HATCH_CORNER_RADIUS).fill(defenceColour.gunLight);
  return g;
}

export class Defence extends Container {
  private readonly bases = new Graphics();
  private readonly ground = new Graphics();
  private readonly guns = new Container();
  private readonly air = new Graphics();
  private readonly walls = new Graphics();
  private readonly gateLeaves = new Graphics();
  /** The gates in the order of `gateSpots`. */
  private gates: Gate[] = [];
  private drawnFor = "";
  private turrets: Turret[] = [];
  private biters: Biter[] = [];
  private tracers: Tracer[] = [];
  private secondsToNextWave = FIRST_WAVE_DELAY_SECONDS;
  private turretsFor = "";

  constructor(floorLayout: FloorLayout) {
    super();
    this.addChild(this.ground, this.walls, this.gateLeaves, this.bases, this.guns, this.air);
    this.update(floorLayout);
  }

  /** Turrets follow the factories' rects and stay clear of the gates; the biters on their way are dropped when they change. */
  update(floorLayout: FloorLayout): void {
    this.drawWalls(floorLayout);
    const gatePoints = gateSpots(floorLayout).map((spot) => spot.crossingPoint);
    const turretsFor = JSON.stringify([floorLayout.factories.map((factory) => factory.rect), gatePoints]);
    if (turretsFor === this.turretsFor) {
      return;
    }
    this.turretsFor = turretsFor;
    this.guns.removeChildren().forEach((gun) => gun.destroy());
    this.rest();
    const g = this.bases.clear();
    const spots = floorLayout.factories
      .flatMap(({ rect }) => turretSpots(rect.w, rect.h).map((spot) => ({ ...spot, x: rect.x + spot.x, y: rect.y + spot.y })))
      .filter((spot) => gatePoints.every((gate) => Math.hypot(spot.x - gate.x, spot.y - gate.y) >= GATE_CLEARANCE));
    this.turrets = spots.map((spot) => {
      const x = spot.x * TILE;
      const y = spot.y * TILE;
      g.circle(x + TURRET_SHADOW_OFFSET_X, y + TURRET_SHADOW_OFFSET_Y, TURRET_RING_RADIUS).fill({ color: SHADOW_COLOUR, alpha: TURRET_SHADOW_OPACITY });
      g.circle(x, y, TURRET_RING_RADIUS).fill(defenceColour.ring);
      g.circle(x, y, TURRET_BASE_RADIUS).fill(defenceColour.base);
      const gun = drawGun();
      gun.position.set(x, y);
      gun.rotation = Math.atan2(spot.outY, spot.outX);
      this.guns.addChild(gun);
      return { x, y, outX: spot.outX, outY: spot.outY, gun, cooldownSeconds: 0, flashSeconds: 0 };
    });
  }

  /** The wall around each factory, left open at its gates. */
  private drawWalls(floorLayout: FloorLayout): void {
    const wallGateSpots = gateSpots(floorLayout);
    const drawnFor = JSON.stringify([floorLayout.factories.map((factory) => factory.rect), wallGateSpots]);
    if (drawnFor === this.drawnFor) {
      return;
    }
    this.drawnFor = drawnFor;
    this.gates = wallGateSpots.map(gateOf);
    const g = this.walls.clear();
    const block = ({ left, top, width, height }: { left: number; top: number; width: number; height: number }) => {
      g.rect(left + WALL_SHADOW_OFFSET_X, top + WALL_SHADOW_OFFSET_Y, width, height).fill({ color: SHADOW_COLOUR, alpha: WALL_SHADOW_OPACITY });
      g.rect(left, top, width, height).fill(defenceColour.wall);
      g.rect(left, top, width, Math.min(height, WALL_HIGHLIGHT_THICKNESS)).fill(defenceColour.wallLight);
    };
    for (const factory of floorLayout.factories) {
      const left = factory.rect.x * TILE;
      const top = factory.rect.y * TILE;
      const width = factory.rect.w * TILE;
      const height = factory.rect.h * TILE;
      for (const wall of ["north", "south", "west", "east"] as const) {
        const level = wall === "north" || wall === "south";
        const { across } = gateOf({ factoryLayout: factory, wall, crossingPoint: factory.rect, trackIndex: 0 });
        const piece = (fromPosition: number, toPosition: number) =>
          level
            ? block({ left: fromPosition, top: across, width: toPosition - fromPosition, height: WALL_THICKNESS })
            : block({ left: across, top: fromPosition, width: WALL_THICKNESS, height: toPosition - fromPosition });
        // The north and south walls cover the corners.
        let fromPosition = level ? left - WALL_THICKNESS : top;
        const openings = wallGateSpots.filter((spot) => spot.factoryLayout === factory && spot.wall === wall).map((spot) => gateOf(spot).along);
        for (const centrePosition of openings.sort((a, b) => a - b)) {
          piece(fromPosition, centrePosition - GATE_LENGTH / 2);
          for (const postPosition of [centrePosition - GATE_LENGTH / 2 - GATE_POST_LENGTH, centrePosition + GATE_LENGTH / 2]) {
            inWall(g, level, { along: postPosition, across: across - GATE_POST_OVERHANG_WIDTH, length: GATE_POST_LENGTH, thickness: WALL_THICKNESS + 2 * GATE_POST_OVERHANG_WIDTH }).fill(defenceColour.post);
          }
          fromPosition = centrePosition + GATE_LENGTH / 2;
        }
        piece(fromPosition, level ? left + width + WALL_THICKNESS : top + height);
        if (level) {
          // The joints between the wall's segments.
          for (let x = left; x < left + width; x += TILE) {
            if (openings.every((centre) => Math.abs(x - centre) > GATE_LENGTH / 2 + GATE_POST_LENGTH)) {
              g.rect(x, across, WALL_JOINT_THICKNESS, WALL_THICKNESS).fill({ color: WALL_JOINT_COLOUR, alpha: WALL_JOINT_OPACITY });
            }
          }
        }
      }
    }
    this.setGates([]);
  }

  /**
   * How open the gates are, 0 (closed) to 1, in the order of `gateSpots`.
   * A missing value is a closed gate. The two leaves of a gate slide apart along the wall.
   */
  setGates(openings: number[]): void {
    const g = this.gateLeaves.clear();
    this.gates.forEach(({ level, along, across }, index) => {
      const leafLength = (GATE_LENGTH / 2) * (1 - (openings[index] ?? 0));
      if (leafLength < SHORTEST_GATE_LEAF_LENGTH) {
        return;
      }
      const slab = (fromPosition: number, length: number, colour: number) =>
        inWall(g, level, { along: fromPosition, across: across + GATE_LEAF_INSET_WIDTH, length, thickness: WALL_THICKNESS - 2 * GATE_LEAF_INSET_WIDTH }).fill(colour);
      slab(along - GATE_LENGTH / 2, leafLength, defenceColour.gate);
      slab(along + GATE_LENGTH / 2 - leafLength, leafLength, defenceColour.gate);
      slab(along - GATE_LENGTH / 2 + leafLength - GATE_LEAF_EDGE_LENGTH, GATE_LEAF_EDGE_LENGTH, defenceColour.gateEdge);
      slab(along + GATE_LENGTH / 2 - leafLength, GATE_LEAF_EDGE_LENGTH, defenceColour.gateEdge);
    });
  }

  /** Motion is off: no biter, no shot; the turrets stand where they point. */
  rest(): void {
    this.biters = [];
    this.tracers = [];
    this.ground.clear();
    this.air.clear();
  }

  private sendWave(): void {
    const turret = this.turrets[Math.floor(Math.random() * this.turrets.length)];
    if (!turret) {
      return;
    }
    const count = SMALLEST_WAVE_BITER_COUNT + Math.floor(Math.random() * RANDOM_WAVE_BITER_COUNT);
    const distance = (SHORTEST_WAVE_DISTANCE + Math.random() * RANDOM_WAVE_DISTANCE) * TILE;
    const along = (Math.random() - 0.5) * WAVE_START_WIDTH * TILE;
    for (let index = 0; index < count; index += 1) {
      const size = SMALLEST_BITER_SCALE + Math.random() * RANDOM_BITER_SCALE;
      this.biters.push({
        x: turret.x + turret.outX * distance - turret.outY * along + (Math.random() - 0.5) * WAVE_SCATTER_WIDTH * TILE,
        y: turret.y + turret.outY * distance + turret.outX * along + (Math.random() - 0.5) * WAVE_SCATTER_WIDTH * TILE,
        headingAngle: 0,
        size,
        speed: (SLOWEST_BITER_SPEED + Math.random() * RANDOM_BITER_SPEED) * TILE,
        health: Math.round(BASE_SHOT_COUNT + size * SHOT_COUNT_PER_BITER_SCALE),
        targetTurret: turret,
        dead: false,
        corpseSeconds: CORPSE_SECONDS,
        strideAngle: Math.random() * RANDOM_STRIDE_ANGLE,
      });
    }
  }

  advance(deltaMs: number): void {
    const elapsedSeconds = Math.min(deltaMs, LONGEST_FRAME_MILLISECONDS) / MILLISECONDS_PER_SECOND;
    this.secondsToNextWave -= elapsedSeconds;
    if (this.secondsToNextWave <= 0) {
      this.secondsToNextWave = SHORTEST_WAVE_DELAY_SECONDS + Math.random() * RANDOM_WAVE_DELAY_SECONDS;
      if (this.biters.length < this.turrets.length * BITER_COUNT_LIMIT_PER_TURRET) {
        this.sendWave();
      }
    }

    for (const biter of this.biters) {
      if (biter.dead) {
        biter.corpseSeconds -= elapsedSeconds;
        continue;
      }
      const dx = biter.targetTurret.x - biter.x;
      const dy = biter.targetTurret.y - biter.y;
      const distance = Math.hypot(dx, dy);
      biter.headingAngle = Math.atan2(dy, dx);
      biter.strideAngle += elapsedSeconds * STRIDE_ANGLE_PER_SECOND;
      if (distance > REACH_DISTANCE) {
        const weaveAngle = Math.sin(biter.strideAngle * WEAVE_TO_STRIDE_RATIO) * WEAVE_ANGLE;
        biter.x += Math.cos(biter.headingAngle + weaveAngle) * biter.speed * elapsedSeconds;
        biter.y += Math.sin(biter.headingAngle + weaveAngle) * biter.speed * elapsedSeconds;
      }
    }
    this.biters = this.biters.filter((biter) => !biter.dead || biter.corpseSeconds > 0);

    for (const turret of this.turrets) {
      turret.flashSeconds -= elapsedSeconds;
      turret.cooldownSeconds -= elapsedSeconds;
      let preyBiter: Biter | null = null;
      let nearestDistance = SHOOTING_DISTANCE;
      for (const biter of this.biters) {
        if (biter.dead) {
          continue;
        }
        const distance = Math.hypot(biter.x - turret.x, biter.y - turret.y);
        if (distance < nearestDistance) {
          nearestDistance = distance;
          preyBiter = biter;
        }
      }
      if (!preyBiter) {
        continue;
      }
      const aimAngle = Math.atan2(preyBiter.y - turret.y, preyBiter.x - turret.x);
      const turnAngle = Math.atan2(Math.sin(aimAngle - turret.gun.rotation), Math.cos(aimAngle - turret.gun.rotation));
      turret.gun.rotation += Math.max(-TURN_PER_SECOND * elapsedSeconds, Math.min(TURN_PER_SECOND * elapsedSeconds, turnAngle));
      if (turret.cooldownSeconds <= 0 && Math.abs(turnAngle) < AIM_TOLERANCE_ANGLE) {
        turret.cooldownSeconds = SHOT_SECONDS;
        turret.flashSeconds = TRACER_SECONDS;
        const muzzleDistance = 20;
        this.tracers.push({
          fromX: turret.x + Math.cos(turret.gun.rotation) * muzzleDistance,
          fromY: turret.y + Math.sin(turret.gun.rotation) * muzzleDistance,
          toX: preyBiter.x + (Math.random() - 0.5) * SHOT_SCATTER_WIDTH,
          toY: preyBiter.y + (Math.random() - 0.5) * SHOT_SCATTER_WIDTH,
          secondsLeft: TRACER_SECONDS,
        });
        preyBiter.health -= 1;
        if (preyBiter.health <= 0) {
          preyBiter.dead = true;
        }
      }
    }
    for (const tracer of this.tracers) {
      tracer.secondsLeft -= elapsedSeconds;
    }
    this.tracers = this.tracers.filter((tracer) => tracer.secondsLeft > 0);
    this.draw();
  }

  private draw(): void {
    const ground = this.ground.clear();
    const air = this.air.clear();
    for (const biter of this.biters) {
      const radius = BITER_RADIUS * biter.size;
      if (biter.dead) {
        const alpha = Math.min(1, biter.corpseSeconds / CORPSE_FADE_SECONDS) * CORPSE_OPACITY;
        ground.circle(biter.x, biter.y, radius * BLOOD_POOL_RADIUS_SHARE).fill({ color: defenceColour.blood, alpha: alpha * BLOOD_OPACITY_SHARE });
        ground
          .circle(biter.x + radius * BLOOD_SPLASH_OFFSET_X_SHARE, biter.y - radius * BLOOD_SPLASH_OFFSET_Y_SHARE, radius * BLOOD_SPLASH_RADIUS_SHARE)
          .fill({ color: defenceColour.blood, alpha: alpha * BLOOD_OPACITY_SHARE });
        ground.circle(biter.x, biter.y, radius * CORPSE_RADIUS_SHARE).fill({ color: defenceColour.biterDark, alpha });
        continue;
      }
      const cos = Math.cos(biter.headingAngle);
      const sin = Math.sin(biter.headingAngle);
      // Three pairs of legs swinging in turn, then the abdomen, the body and the head with its two mandibles.
      for (let legPairIndex = -1; legPairIndex <= 1; legPairIndex += 1) {
        const swingDistance = Math.sin(biter.strideAngle + legPairIndex * LEG_PAIR_STRIDE_ANGLE) * radius * LEG_SWING_DISTANCE_SHARE;
        const rootX = biter.x + cos * legPairIndex * radius * LEG_PAIR_GAP_SHARE;
        const rootY = biter.y + sin * legPairIndex * radius * LEG_PAIR_GAP_SHARE;
        air
          .moveTo(rootX - sin * radius * LEG_REACH_SHARE + cos * swingDistance, rootY + cos * radius * LEG_REACH_SHARE + sin * swingDistance)
          .lineTo(rootX, rootY)
          .lineTo(rootX + sin * radius * LEG_REACH_SHARE - cos * swingDistance, rootY - cos * radius * LEG_REACH_SHARE - sin * swingDistance);
      }
      air.stroke({ width: LEG_THICKNESS * biter.size, color: defenceColour.biterDark });
      air.circle(biter.x - cos * radius * ABDOMEN_DISTANCE_SHARE, biter.y - sin * radius * ABDOMEN_DISTANCE_SHARE, radius * ABDOMEN_RADIUS_SHARE).fill(defenceColour.biterDark);
      air.circle(biter.x, biter.y, radius * BODY_RADIUS_SHARE).fill(defenceColour.biter);
      air.circle(biter.x + cos * radius * HEAD_DISTANCE_SHARE, biter.y + sin * radius * HEAD_DISTANCE_SHARE, radius * HEAD_RADIUS_SHARE).fill(defenceColour.biterLight);
      air
        .moveTo(biter.x + cos * radius * MANDIBLE_ROOT_DISTANCE_SHARE - sin * radius * MANDIBLE_ROOT_SIDE_OFFSET_SHARE, biter.y + sin * radius * MANDIBLE_ROOT_DISTANCE_SHARE + cos * radius * MANDIBLE_ROOT_SIDE_OFFSET_SHARE)
        .lineTo(biter.x + cos * radius * MANDIBLE_TIP_DISTANCE_SHARE - sin * radius * MANDIBLE_TIP_SIDE_OFFSET_SHARE, biter.y + sin * radius * MANDIBLE_TIP_DISTANCE_SHARE + cos * radius * MANDIBLE_TIP_SIDE_OFFSET_SHARE)
        .moveTo(biter.x + cos * radius * MANDIBLE_ROOT_DISTANCE_SHARE + sin * radius * MANDIBLE_ROOT_SIDE_OFFSET_SHARE, biter.y + sin * radius * MANDIBLE_ROOT_DISTANCE_SHARE - cos * radius * MANDIBLE_ROOT_SIDE_OFFSET_SHARE)
        .lineTo(biter.x + cos * radius * MANDIBLE_TIP_DISTANCE_SHARE + sin * radius * MANDIBLE_TIP_SIDE_OFFSET_SHARE, biter.y + sin * radius * MANDIBLE_TIP_DISTANCE_SHARE - cos * radius * MANDIBLE_TIP_SIDE_OFFSET_SHARE)
        .stroke({ width: MANDIBLE_THICKNESS * biter.size, color: defenceColour.biterDark });
    }
    for (const tracer of this.tracers) {
      air.moveTo(tracer.fromX, tracer.fromY).lineTo(tracer.toX, tracer.toY).stroke({ width: TRACER_THICKNESS, color: defenceColour.tracer, alpha: TRACER_OPACITY });
      air.circle(tracer.toX, tracer.toY, IMPACT_RADIUS).fill({ color: defenceColour.flash, alpha: IMPACT_OPACITY });
    }
    for (const turret of this.turrets) {
      if (turret.flashSeconds > 0) {
        air
          .circle(turret.x + Math.cos(turret.gun.rotation) * FLASH_DISTANCE, turret.y + Math.sin(turret.gun.rotation) * FLASH_DISTANCE, FLASH_RADIUS)
          .fill({ color: defenceColour.flash, alpha: FLASH_OPACITY });
      }
    }
  }
}
