// The floor's defence, for show only: a wall around each factory with its gates for the railway, gun turrets on the margin
// inside the walls, and biters that come out of the dark,
// run at a turret and are shot down before or as they reach it. It reads nothing from the work items and nobody can tap it:
// it must stay a decoration, and never carry a figure.
import { Container, Graphics, type ContainerChild } from "pixi.js";
import type { FactoryLayout } from "../layout/factory/factoryLayout";
import type { FloorLayout } from "../layout/floorLayout";
import type { Point, Rect } from "../layout/geometry";
import { Side } from "../layout/Side";
import { defenceColour, shadowColour, TILE } from "./floorPalette";
import { type GateSpot, gateSpots } from "./gates";
import { MILLISECONDS_PER_SECOND } from "./timeUnits";

/** Tiles between two turrets along an edge. */
const TURRET_DISTANCE: number = 9;
/** Tiles of bare ground shown around the floor so the fights are in view. */
export const DEFENCE_APRON_WIDTH: number = 6.5;
/** The wall's thickness, and the opening of a gate, in pixels. */
const WALL_THICKNESS: number = 14;
const GATE_LENGTH: number = 2.6 * TILE;
/** No turret stands nearer than this to a gate, in tiles: it would be on the track. */
const GATE_CLEARANCE: number = 2;
const SHOOTING_DISTANCE: number = 4.2 * TILE;
const REACH_DISTANCE: number = 0.75 * TILE;
const SHOT_SECONDS: number = 0.14;
const TRACER_SECONDS: number = 0.07;
const CORPSE_SECONDS: number = 4;
const TURN_PER_SECOND: number = 9;
/** A turret fires once its gun points this near to its biter, in radians. */
const AIM_TOLERANCE_ANGLE: number = 0.3;
/** From the centre of the gun to the middle of the flash of its shot. */
const FLASH_DISTANCE: number = 22;
/** From the centre of the gun to where the tracer of its shot starts. */
const TRACER_START_DISTANCE: number = 20;
/** From the floor's edge to the centre of a turret, in tiles. */
const TURRET_INSET_DISTANCE: number = 0.5;

const WALL_SHADOW_OFFSET_X: number = 3;
const WALL_SHADOW_OFFSET_Y: number = 4;
const WALL_SHADOW_OPACITY: number = 0.4;
const WALL_HIGHLIGHT_THICKNESS: number = 3;
const WALL_JOINT_THICKNESS: number = 1;
const WALL_JOINT_COLOUR: number = 0x000000;
const WALL_JOINT_OPACITY: number = 0.3;

const GATE_POST_LENGTH: number = 8;
/** A post stands out of the wall by this much on each side. */
const GATE_POST_OVERHANG_WIDTH: number = 3;
const GATE_LEAF_INSET_WIDTH: number = 2;
const GATE_LEAF_EDGE_LENGTH: number = 3;
/** Of an opening gate, a leaf shorter than this is no longer drawn. */
const SHORTEST_GATE_LEAF_LENGTH: number = 1;

const TURRET_RING_RADIUS: number = 15;
const TURRET_BASE_RADIUS: number = 12.5;
const TURRET_SHADOW_OFFSET_X: number = 2;
const TURRET_SHADOW_OFFSET_Y: number = 3;
const TURRET_SHADOW_OPACITY: number = 0.4;

/** The gun is drawn pointing east, around its own centre: offsets along it are x, and its two barrels lie on either side of its axis. */
const BARREL_OFFSET_X: number = 4;
const BARREL_LENGTH: number = 15;
const BARREL_THICKNESS: number = 3;
const BARREL_GAP_FROM_AXIS: number = 2;
const MUZZLE_OFFSET_X: number = 17;
const MUZZLE_LENGTH: number = 3;
const MUZZLE_THICKNESS: number = 4;
const MUZZLE_GAP_FROM_AXIS: number = 1.5;
const GUN_BODY_BACK_DISTANCE: number = 9;
const GUN_BODY_LENGTH: number = 16;
const GUN_BODY_WIDTH: number = 16;
const GUN_BODY_CORNER_RADIUS: number = 4;
const HATCH_BACK_DISTANCE: number = 6;
const HATCH_LENGTH: number = 8;
const HATCH_WIDTH: number = 10;
const HATCH_CORNER_RADIUS: number = 2;

const FIRST_WAVE_DELAY_SECONDS: number = 1;
const SHORTEST_WAVE_DELAY_SECONDS: number = 0.2;
const RANDOM_WAVE_DELAY_SECONDS: number = 0.7;
/** No wave is sent while there are this many biters for each turret, the dead ones included. */
const BITER_COUNT_LIMIT_PER_TURRET: number = 8;
/** A wave has at least the smallest count; chance adds up to one less than the random count. */
const SMALLEST_WAVE_BITER_COUNT: number = 3;
const RANDOM_WAVE_BITER_COUNT: number = 6;
/** Where a wave starts, in tiles: how far out from its turret, and over what width beside it and around the wave's middle. */
const SHORTEST_WAVE_DISTANCE: number = 7;
const RANDOM_WAVE_DISTANCE: number = 3;
const WAVE_START_WIDTH: number = 8;
const WAVE_SCATTER_WIDTH: number = 4;

/** A biter's size is a scale: 1 is the size its radius is given for. */
const SMALLEST_BITER_SCALE: number = 0.7;
const RANDOM_BITER_SCALE: number = 0.7;
/** Tiles per second. */
const SLOWEST_BITER_SPEED: number = 1.6;
const RANDOM_BITER_SPEED: number = 1.6;
/** The number of shots a biter takes: a fixed part, and what its size adds. */
const BASE_SHOT_COUNT: number = 1;
const SHOT_COUNT_PER_BITER_SCALE: number = 3;
/** The biters' legs do not swing in step: each starts at a random angle below this one. */
const RANDOM_STRIDE_ANGLE: number = 6;
const STRIDE_ANGLE_PER_SECOND: number = 14;
/** A running biter weaves: how far it turns aside, and how fast compared with its legs. */
const WEAVE_ANGLE: number = 0.35;
const WEAVE_TO_STRIDE_RATIO: number = 0.35;

/** After a pause of the page, the fight goes on as if no more than this had passed. */
const LONGEST_FRAME_MILLISECONDS: number = 100;

const BITER_RADIUS: number = 9;

/** The parts of a biter, alive or dead, are measured as shares of its radius. */
const CORPSE_FADE_SECONDS: number = 1.5;
const CORPSE_OPACITY: number = 0.8;
const CORPSE_RADIUS_SHARE: number = 0.8;
/** The blood's opacity, as a share of the corpse's. */
const BLOOD_OPACITY_SHARE: number = 0.7;
const BLOOD_POOL_RADIUS_SHARE: number = 1.5;
const BLOOD_SPLASH_OFFSET_X_SHARE: number = 0.9;
const BLOOD_SPLASH_OFFSET_Y_SHARE: number = 0.5;
const BLOOD_SPLASH_RADIUS_SHARE: number = 0.6;

const LEG_PAIR_GAP_SHARE: number = 0.55;
const LEG_REACH_SHARE: number = 1.5;
const LEG_SWING_DISTANCE_SHARE: number = 0.35;
/** How far each pair of legs is in its stride ahead of the pair behind it. */
const LEG_PAIR_STRIDE_ANGLE: number = 2;
const LEG_THICKNESS: number = 1.6;
const ABDOMEN_DISTANCE_SHARE: number = 0.9;
const ABDOMEN_RADIUS_SHARE: number = 0.75;
const BODY_RADIUS_SHARE: number = 0.85;
const HEAD_DISTANCE_SHARE: number = 0.95;
const HEAD_RADIUS_SHARE: number = 0.55;
/** A mandible runs from its root on the head to its tip: how far each is ahead of the body's centre, and to the side of its axis. */
const MANDIBLE_ROOT_DISTANCE_SHARE: number = 1.3;
const MANDIBLE_ROOT_SIDE_OFFSET_SHARE: number = 0.35;
const MANDIBLE_TIP_DISTANCE_SHARE: number = 1.85;
const MANDIBLE_TIP_SIDE_OFFSET_SHARE: number = 0.12;
const MANDIBLE_THICKNESS: number = 1.6;

/** The shots at a biter end anywhere in a square of this width around its centre. */
const SHOT_SCATTER_WIDTH: number = 6;
const TRACER_THICKNESS: number = 1.5;
const TRACER_OPACITY: number = 0.9;
const IMPACT_RADIUS: number = 2.5;
const IMPACT_OPACITY: number = 0.9;
const FLASH_RADIUS: number = 5;
const FLASH_OPACITY: number = 0.85;

/** A gate as it is drawn: its centre along its wall and the outer or inner edge it starts from across it, in pixels. */
interface Gate {
  /** True in a north or south wall, where "along" is x. */
  isLevel: boolean;
  alongPosition: number;
  acrossPosition: number;
}

/** A rectangle given along and across a wall. */
function inWall(
  g: Graphics,
  isLevel: boolean,
  { alongPosition, acrossPosition, length, thickness }: { alongPosition: number; acrossPosition: number; length: number; thickness: number },
): Graphics {
  return isLevel ? g.rect(alongPosition, acrossPosition, length, thickness) : g.rect(acrossPosition, alongPosition, thickness, length);
}

/** The gate of a spot: across its wall it starts at the left or top edge of the wall. */
function gateOf({ factoryLayout, wall, crossingPoint }: GateSpot): Gate {
  const { x, y, w, h }: Rect = factoryLayout.rect;
  const isLevel: boolean = wall === Side.North || wall === Side.South;
  const acrossPosition: number = { north: y * TILE - WALL_THICKNESS, south: (y + h) * TILE, west: x * TILE - WALL_THICKNESS, east: (x + w) * TILE }[wall];
  return { isLevel, alongPosition: (isLevel ? crossingPoint.x : crossingPoint.y) * TILE, acrossPosition };
}

interface TurretSpot extends Point {
  /** Unit vector pointing away from the floor: where its biters come from. */
  outX: number;
  outY: number;
}

interface Turret extends TurretSpot {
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

function turretSpots(width: number, height: number): TurretSpot[] {
  const turretSpots: TurretSpot[] = [];
  const acrossCount: number = Math.max(1, Math.round(width / TURRET_DISTANCE));
  for (let index: number = 0; index <= acrossCount; index += 1) {
    const x: number = TURRET_INSET_DISTANCE + (index / acrossCount) * (width - 2 * TURRET_INSET_DISTANCE);
    turretSpots.push({ x, y: TURRET_INSET_DISTANCE, outX: 0, outY: -1 }, { x, y: height - TURRET_INSET_DISTANCE, outX: 0, outY: 1 });
  }
  const downCount: number = Math.max(1, Math.round(height / TURRET_DISTANCE));
  for (let index: number = 1; index < downCount; index += 1) {
    const y: number = TURRET_INSET_DISTANCE + (index / downCount) * (height - 2 * TURRET_INSET_DISTANCE);
    turretSpots.push({ x: TURRET_INSET_DISTANCE, y, outX: -1, outY: 0 }, { x: width - TURRET_INSET_DISTANCE, y, outX: 1, outY: 0 });
  }
  return turretSpots;
}

function drawBarrels(g: Graphics): void {
  g.rect(BARREL_OFFSET_X, -(BARREL_GAP_FROM_AXIS + BARREL_THICKNESS), BARREL_LENGTH, BARREL_THICKNESS).fill(defenceColour.barrel);
  g.rect(BARREL_OFFSET_X, BARREL_GAP_FROM_AXIS, BARREL_LENGTH, BARREL_THICKNESS).fill(defenceColour.barrel);
  g.rect(MUZZLE_OFFSET_X, -(MUZZLE_GAP_FROM_AXIS + MUZZLE_THICKNESS), MUZZLE_LENGTH, MUZZLE_THICKNESS).fill(defenceColour.ring);
  g.rect(MUZZLE_OFFSET_X, MUZZLE_GAP_FROM_AXIS, MUZZLE_LENGTH, MUZZLE_THICKNESS).fill(defenceColour.ring);
}

/** The body of the gun over its barrels, with its hatch. */
function drawGunBody(g: Graphics): void {
  g.roundRect(-GUN_BODY_BACK_DISTANCE, -GUN_BODY_WIDTH / 2, GUN_BODY_LENGTH, GUN_BODY_WIDTH, GUN_BODY_CORNER_RADIUS).fill(defenceColour.gun);
  g.roundRect(-HATCH_BACK_DISTANCE, -HATCH_WIDTH / 2, HATCH_LENGTH, HATCH_WIDTH, HATCH_CORNER_RADIUS).fill(defenceColour.gunLight);
}

function drawGun(): Graphics {
  const g: Graphics = new Graphics();
  drawBarrels(g);
  drawGunBody(g);
  return g;
}

/** The ring a turret stands on, with its shadow, at a point in pixels. */
function drawTurretBase(g: Graphics, { x, y }: Point): void {
  g.circle(x + TURRET_SHADOW_OFFSET_X, y + TURRET_SHADOW_OFFSET_Y, TURRET_RING_RADIUS).fill({ color: shadowColour, alpha: TURRET_SHADOW_OPACITY });
  g.circle(x, y, TURRET_RING_RADIUS).fill(defenceColour.ring);
  g.circle(x, y, TURRET_BASE_RADIUS).fill(defenceColour.base);
}

/** The turret spots around every factory, in tiles of the floor, but for those a gate is near. */
function turretSpotsClearOfGates(floorLayout: FloorLayout, gatePoints: Point[]): TurretSpot[] {
  return floorLayout.factories
    .flatMap(({ rect }: FactoryLayout): TurretSpot[] => turretSpots(rect.w, rect.h).map((spot: TurretSpot): TurretSpot => ({ ...spot, x: rect.x + spot.x, y: rect.y + spot.y })))
    .filter((spot: TurretSpot): boolean => gatePoints.every((gatePoint: Point): boolean => Math.hypot(spot.x - gatePoint.x, spot.y - gatePoint.y) >= GATE_CLEARANCE));
}

function drawWallBlock(g: Graphics, { left, top, width, height }: { left: number; top: number; width: number; height: number }): void {
  g.rect(left + WALL_SHADOW_OFFSET_X, top + WALL_SHADOW_OFFSET_Y, width, height).fill({ color: shadowColour, alpha: WALL_SHADOW_OPACITY });
  g.rect(left, top, width, height).fill(defenceColour.wall);
  g.rect(left, top, width, Math.min(height, WALL_HIGHLIGHT_THICKNESS)).fill(defenceColour.wallLight);
}

/** A length of a wall, from one position along it to another. */
function drawWallPiece(g: Graphics, { isLevel, acrossPosition }: Pick<Gate, "isLevel" | "acrossPosition">, { fromPosition, toPosition }: { fromPosition: number; toPosition: number }): void {
  if (isLevel) {
    drawWallBlock(g, { left: fromPosition, top: acrossPosition, width: toPosition - fromPosition, height: WALL_THICKNESS });
  } else {
    drawWallBlock(g, { left: acrossPosition, top: fromPosition, width: WALL_THICKNESS, height: toPosition - fromPosition });
  }
}

/** The two posts a gate slides between. */
function drawGatePosts(g: Graphics, { isLevel, alongPosition, acrossPosition }: Gate): void {
  for (const postPosition of [alongPosition - GATE_LENGTH / 2 - GATE_POST_LENGTH, alongPosition + GATE_LENGTH / 2]) {
    inWall(g, isLevel, { alongPosition: postPosition, acrossPosition: acrossPosition - GATE_POST_OVERHANG_WIDTH, length: GATE_POST_LENGTH, thickness: WALL_THICKNESS + 2 * GATE_POST_OVERHANG_WIDTH }).fill(defenceColour.post);
  }
}

/** The joints between the segments of a north or south wall, clear of its gates. */
function drawWallJoints(g: Graphics, { left, width, acrossPosition, gatePositions }: { left: number; width: number; acrossPosition: number; gatePositions: number[] }): void {
  for (let x: number = left; x < left + width; x += TILE) {
    if (gatePositions.every((gatePosition: number): boolean => Math.abs(x - gatePosition) > GATE_LENGTH / 2 + GATE_POST_LENGTH)) {
      g.rect(x, acrossPosition, WALL_JOINT_THICKNESS, WALL_THICKNESS).fill({ color: WALL_JOINT_COLOUR, alpha: WALL_JOINT_OPACITY });
    }
  }
}

/** One side of a factory's wall, left open at its gates. */
function drawWall(g: Graphics, { factoryLayout, wall, wallGateSpots }: { factoryLayout: FactoryLayout; wall: Side; wallGateSpots: GateSpot[] }): void {
  const left: number = factoryLayout.rect.x * TILE;
  const top: number = factoryLayout.rect.y * TILE;
  const width: number = factoryLayout.rect.w * TILE;
  const height: number = factoryLayout.rect.h * TILE;
  const isLevel: boolean = wall === Side.North || wall === Side.South;
  const { acrossPosition }: Gate = gateOf({ factoryLayout, wall, crossingPoint: factoryLayout.rect, trackIndex: 0 });
  // The north and south walls cover the corners.
  let fromPosition: number = isLevel ? left - WALL_THICKNESS : top;
  const gatePositions: number[] = wallGateSpots
    .filter((spot: GateSpot): boolean => spot.factoryLayout === factoryLayout && spot.wall === wall)
    .map((spot: GateSpot): number => gateOf(spot).alongPosition)
    .sort((position: number, otherPosition: number): number => position - otherPosition);
  for (const centrePosition of gatePositions) {
    drawWallPiece(g, { isLevel, acrossPosition }, { fromPosition, toPosition: centrePosition - GATE_LENGTH / 2 });
    drawGatePosts(g, { isLevel, alongPosition: centrePosition, acrossPosition });
    fromPosition = centrePosition + GATE_LENGTH / 2;
  }
  drawWallPiece(g, { isLevel, acrossPosition }, { fromPosition, toPosition: isLevel ? left + width + WALL_THICKNESS : top + height });
  if (isLevel) {
    drawWallJoints(g, { left, width, acrossPosition, gatePositions });
  }
}

function drawCorpse(ground: Graphics, biter: Biter): void {
  const radius: number = BITER_RADIUS * biter.size;
  const alpha: number = Math.min(1, biter.corpseSeconds / CORPSE_FADE_SECONDS) * CORPSE_OPACITY;
  ground.circle(biter.x, biter.y, radius * BLOOD_POOL_RADIUS_SHARE).fill({ color: defenceColour.blood, alpha: alpha * BLOOD_OPACITY_SHARE });
  ground
    .circle(biter.x + radius * BLOOD_SPLASH_OFFSET_X_SHARE, biter.y - radius * BLOOD_SPLASH_OFFSET_Y_SHARE, radius * BLOOD_SPLASH_RADIUS_SHARE)
    .fill({ color: defenceColour.blood, alpha: alpha * BLOOD_OPACITY_SHARE });
  ground.circle(biter.x, biter.y, radius * CORPSE_RADIUS_SHARE).fill({ color: defenceColour.biterDark, alpha });
}

/** Three pairs of legs swinging in turn. */
function drawLegs(air: Graphics, biter: Biter): void {
  const radius: number = BITER_RADIUS * biter.size;
  const cos: number = Math.cos(biter.headingAngle);
  const sin: number = Math.sin(biter.headingAngle);
  for (let legPairIndex: number = -1; legPairIndex <= 1; legPairIndex += 1) {
    const swingDistance: number = Math.sin(biter.strideAngle + legPairIndex * LEG_PAIR_STRIDE_ANGLE) * radius * LEG_SWING_DISTANCE_SHARE;
    const rootX: number = biter.x + cos * legPairIndex * radius * LEG_PAIR_GAP_SHARE;
    const rootY: number = biter.y + sin * legPairIndex * radius * LEG_PAIR_GAP_SHARE;
    air
      .moveTo(rootX - sin * radius * LEG_REACH_SHARE + cos * swingDistance, rootY + cos * radius * LEG_REACH_SHARE + sin * swingDistance)
      .lineTo(rootX, rootY)
      .lineTo(rootX + sin * radius * LEG_REACH_SHARE - cos * swingDistance, rootY - cos * radius * LEG_REACH_SHARE - sin * swingDistance);
  }
  air.stroke({ width: LEG_THICKNESS * biter.size, color: defenceColour.biterDark });
}

/** The abdomen, the body and the head. */
function drawBiterBody(air: Graphics, biter: Biter): void {
  const radius: number = BITER_RADIUS * biter.size;
  const cos: number = Math.cos(biter.headingAngle);
  const sin: number = Math.sin(biter.headingAngle);
  air.circle(biter.x - cos * radius * ABDOMEN_DISTANCE_SHARE, biter.y - sin * radius * ABDOMEN_DISTANCE_SHARE, radius * ABDOMEN_RADIUS_SHARE).fill(defenceColour.biterDark);
  air.circle(biter.x, biter.y, radius * BODY_RADIUS_SHARE).fill(defenceColour.biter);
  air.circle(biter.x + cos * radius * HEAD_DISTANCE_SHARE, biter.y + sin * radius * HEAD_DISTANCE_SHARE, radius * HEAD_RADIUS_SHARE).fill(defenceColour.biterLight);
}

function drawMandibles(air: Graphics, biter: Biter): void {
  const radius: number = BITER_RADIUS * biter.size;
  const cos: number = Math.cos(biter.headingAngle);
  const sin: number = Math.sin(biter.headingAngle);
  air
    .moveTo(biter.x + cos * radius * MANDIBLE_ROOT_DISTANCE_SHARE - sin * radius * MANDIBLE_ROOT_SIDE_OFFSET_SHARE, biter.y + sin * radius * MANDIBLE_ROOT_DISTANCE_SHARE + cos * radius * MANDIBLE_ROOT_SIDE_OFFSET_SHARE)
    .lineTo(biter.x + cos * radius * MANDIBLE_TIP_DISTANCE_SHARE - sin * radius * MANDIBLE_TIP_SIDE_OFFSET_SHARE, biter.y + sin * radius * MANDIBLE_TIP_DISTANCE_SHARE + cos * radius * MANDIBLE_TIP_SIDE_OFFSET_SHARE)
    .moveTo(biter.x + cos * radius * MANDIBLE_ROOT_DISTANCE_SHARE + sin * radius * MANDIBLE_ROOT_SIDE_OFFSET_SHARE, biter.y + sin * radius * MANDIBLE_ROOT_DISTANCE_SHARE - cos * radius * MANDIBLE_ROOT_SIDE_OFFSET_SHARE)
    .lineTo(biter.x + cos * radius * MANDIBLE_TIP_DISTANCE_SHARE + sin * radius * MANDIBLE_TIP_SIDE_OFFSET_SHARE, biter.y + sin * radius * MANDIBLE_TIP_DISTANCE_SHARE - cos * radius * MANDIBLE_TIP_SIDE_OFFSET_SHARE)
    .stroke({ width: MANDIBLE_THICKNESS * biter.size, color: defenceColour.biterDark });
}

/** A corpse stains the ground; a living biter is over it. */
function drawBiter({ ground, air }: { ground: Graphics; air: Graphics }, biter: Biter): void {
  if (biter.dead) {
    drawCorpse(ground, biter);
    return;
  }
  drawLegs(air, biter);
  drawBiterBody(air, biter);
  drawMandibles(air, biter);
}

function drawTracer(air: Graphics, tracer: Tracer): void {
  air.moveTo(tracer.fromX, tracer.fromY).lineTo(tracer.toX, tracer.toY).stroke({ width: TRACER_THICKNESS, color: defenceColour.tracer, alpha: TRACER_OPACITY });
  air.circle(tracer.toX, tracer.toY, IMPACT_RADIUS).fill({ color: defenceColour.flash, alpha: IMPACT_OPACITY });
}

function drawMuzzleFlash(air: Graphics, turret: Turret): void {
  air
    .circle(turret.x + Math.cos(turret.gun.rotation) * FLASH_DISTANCE, turret.y + Math.sin(turret.gun.rotation) * FLASH_DISTANCE, FLASH_RADIUS)
    .fill({ color: defenceColour.flash, alpha: FLASH_OPACITY });
}

/** Runs at its turret, weaving, until it is in reach of it. */
function moveBiter(biter: Biter, elapsedSeconds: number): void {
  const dx: number = biter.targetTurret.x - biter.x;
  const dy: number = biter.targetTurret.y - biter.y;
  const distance: number = Math.hypot(dx, dy);
  biter.headingAngle = Math.atan2(dy, dx);
  biter.strideAngle += elapsedSeconds * STRIDE_ANGLE_PER_SECOND;
  if (distance > REACH_DISTANCE) {
    const weaveAngle: number = Math.sin(biter.strideAngle * WEAVE_TO_STRIDE_RATIO) * WEAVE_ANGLE;
    biter.x += Math.cos(biter.headingAngle + weaveAngle) * biter.speed * elapsedSeconds;
    biter.y += Math.sin(biter.headingAngle + weaveAngle) * biter.speed * elapsedSeconds;
  }
}

/** The nearest living biter within shooting distance of a turret; null when there is none. */
function preyOf(turret: Turret, biters: Biter[]): Biter | null {
  let preyBiter: Biter | null = null;
  let nearestDistance: number = SHOOTING_DISTANCE;
  for (const biter of biters) {
    if (biter.dead) {
      continue;
    }
    const distance: number = Math.hypot(biter.x - turret.x, biter.y - turret.y);
    if (distance < nearestDistance) {
      nearestDistance = distance;
      preyBiter = biter;
    }
  }
  return preyBiter;
}

/** Turns the gun towards a biter as fast as it goes; how far it still had to turn, in radians. */
function turnGunTowards(turret: Turret, preyBiter: Biter, elapsedSeconds: number): number {
  const aimAngle: number = Math.atan2(preyBiter.y - turret.y, preyBiter.x - turret.x);
  const turnAngle: number = Math.atan2(Math.sin(aimAngle - turret.gun.rotation), Math.cos(aimAngle - turret.gun.rotation));
  turret.gun.rotation += Math.max(-TURN_PER_SECOND * elapsedSeconds, Math.min(TURN_PER_SECOND * elapsedSeconds, turnAngle));
  return turnAngle;
}

/** The tracer of a shot; the biter loses one shot's worth of health. */
function shoot(turret: Turret, preyBiter: Biter): Tracer {
  turret.cooldownSeconds = SHOT_SECONDS;
  turret.flashSeconds = TRACER_SECONDS;
  const tracer: Tracer = {
    fromX: turret.x + Math.cos(turret.gun.rotation) * TRACER_START_DISTANCE,
    fromY: turret.y + Math.sin(turret.gun.rotation) * TRACER_START_DISTANCE,
    toX: preyBiter.x + (Math.random() - 0.5) * SHOT_SCATTER_WIDTH,
    toY: preyBiter.y + (Math.random() - 0.5) * SHOT_SCATTER_WIDTH,
    secondsLeft: TRACER_SECONDS,
  };
  preyBiter.health -= 1;
  if (preyBiter.health <= 0) {
    preyBiter.dead = true;
  }
  return tracer;
}

export class Defence extends Container {
  private readonly bases: Graphics = new Graphics();
  private readonly ground: Graphics = new Graphics();
  private readonly guns: Container = new Container();
  private readonly air: Graphics = new Graphics();
  private readonly walls: Graphics = new Graphics();
  private readonly gateLeaves: Graphics = new Graphics();
  /** The gates in the order of `gateSpots`. */
  private drawnGates: Gate[] = [];
  private drawnWallsKey: string = "";
  private turrets: Turret[] = [];
  private biters: Biter[] = [];
  private tracers: Tracer[] = [];
  private secondsToNextWave: number = FIRST_WAVE_DELAY_SECONDS;
  private placedTurretsKey: string = "";

  constructor(floorLayout: FloorLayout) {
    super();
    this.addChild(this.ground, this.walls, this.gateLeaves, this.bases, this.guns, this.air);
    this.update(floorLayout);
  }

  /** Turrets follow the factories' rects and stay clear of the gates; the biters on their way are dropped when they change. */
  update(floorLayout: FloorLayout): void {
    this.drawWalls(floorLayout);
    this.placeTurrets(floorLayout);
  }

  private placeTurrets(floorLayout: FloorLayout): void {
    const gatePoints: Point[] = gateSpots(floorLayout).map((spot: GateSpot): Point => spot.crossingPoint);
    const placedTurretsKey: string = JSON.stringify([floorLayout.factories.map((factory: FactoryLayout): Rect => factory.rect), gatePoints]);
    if (placedTurretsKey === this.placedTurretsKey) {
      return;
    }
    this.placedTurretsKey = placedTurretsKey;
    this.guns.removeChildren().forEach((gun: ContainerChild): void => gun.destroy());
    this.rest();
    const g: Graphics = this.bases.clear();
    this.turrets = turretSpotsClearOfGates(floorLayout, gatePoints).map((spot: TurretSpot): Turret => this.mountTurret(g, spot));
  }

  private mountTurret(g: Graphics, { x: tileX, y: tileY, outX, outY }: TurretSpot): Turret {
    const x: number = tileX * TILE;
    const y: number = tileY * TILE;
    drawTurretBase(g, { x, y });
    const gun: Graphics = drawGun();
    gun.position.set(x, y);
    gun.rotation = Math.atan2(outY, outX);
    this.guns.addChild(gun);
    return { x, y, outX, outY, gun, cooldownSeconds: 0, flashSeconds: 0 };
  }

  /** The wall around each factory, left open at its gates. */
  private drawWalls(floorLayout: FloorLayout): void {
    const wallGateSpots: GateSpot[] = gateSpots(floorLayout);
    const drawnWallsKey: string = JSON.stringify([floorLayout.factories.map((factory: FactoryLayout): Rect => factory.rect), wallGateSpots]);
    if (drawnWallsKey === this.drawnWallsKey) {
      return;
    }
    this.drawnWallsKey = drawnWallsKey;
    this.drawnGates = wallGateSpots.map(gateOf);
    const g: Graphics = this.walls.clear();
    for (const factoryLayout of floorLayout.factories) {
      for (const wall of [Side.North, Side.South, Side.West, Side.East] as const) {
        drawWall(g, { factoryLayout, wall, wallGateSpots });
      }
    }
    this.setGates([]);
  }

  /**
   * How open the gates are, 0 (closed) to 1, in the order of `gateSpots`.
   * A missing value is a closed gate. The two leaves of a gate slide apart along the wall.
   */
  setGates(openings: number[]): void {
    const g: Graphics = this.gateLeaves.clear();
    this.drawnGates.forEach(({ isLevel, alongPosition, acrossPosition }: Gate, index: number): void => {
      const leafLength: number = (GATE_LENGTH / 2) * (1 - (openings[index] ?? 0));
      if (leafLength < SHORTEST_GATE_LEAF_LENGTH) {
        return;
      }
      const slab = (fromPosition: number, length: number, colour: number): Graphics =>
        inWall(g, isLevel, { alongPosition: fromPosition, acrossPosition: acrossPosition + GATE_LEAF_INSET_WIDTH, length, thickness: WALL_THICKNESS - 2 * GATE_LEAF_INSET_WIDTH }).fill(colour);
      slab(alongPosition - GATE_LENGTH / 2, leafLength, defenceColour.gate);
      slab(alongPosition + GATE_LENGTH / 2 - leafLength, leafLength, defenceColour.gate);
      slab(alongPosition - GATE_LENGTH / 2 + leafLength - GATE_LEAF_EDGE_LENGTH, GATE_LEAF_EDGE_LENGTH, defenceColour.gateEdge);
      slab(alongPosition + GATE_LENGTH / 2 - leafLength, GATE_LEAF_EDGE_LENGTH, defenceColour.gateEdge);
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
    const turret: Turret | undefined = this.turrets[Math.floor(Math.random() * this.turrets.length)];
    if (!turret) {
      return;
    }
    const biterCount: number = SMALLEST_WAVE_BITER_COUNT + Math.floor(Math.random() * RANDOM_WAVE_BITER_COUNT);
    const distance: number = (SHORTEST_WAVE_DISTANCE + Math.random() * RANDOM_WAVE_DISTANCE) * TILE;
    const waveOffset: number = (Math.random() - 0.5) * WAVE_START_WIDTH * TILE;
    for (let index: number = 0; index < biterCount; index += 1) {
      const size: number = SMALLEST_BITER_SCALE + Math.random() * RANDOM_BITER_SCALE;
      this.biters.push({
        x: turret.x + turret.outX * distance - turret.outY * waveOffset + (Math.random() - 0.5) * WAVE_SCATTER_WIDTH * TILE,
        y: turret.y + turret.outY * distance + turret.outX * waveOffset + (Math.random() - 0.5) * WAVE_SCATTER_WIDTH * TILE,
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
    const elapsedSeconds: number = Math.min(deltaMs, LONGEST_FRAME_MILLISECONDS) / MILLISECONDS_PER_SECOND;
    this.sendDueWave(elapsedSeconds);
    this.moveBiters(elapsedSeconds);
    this.fireTurrets(elapsedSeconds);
    this.fadeTracers(elapsedSeconds);
    this.draw();
  }

  private sendDueWave(elapsedSeconds: number): void {
    this.secondsToNextWave -= elapsedSeconds;
    if (this.secondsToNextWave <= 0) {
      this.secondsToNextWave = SHORTEST_WAVE_DELAY_SECONDS + Math.random() * RANDOM_WAVE_DELAY_SECONDS;
      if (this.biters.length < this.turrets.length * BITER_COUNT_LIMIT_PER_TURRET) {
        this.sendWave();
      }
    }
  }

  /** The living run on; the remains of the dead disappear after a while. */
  private moveBiters(elapsedSeconds: number): void {
    for (const biter of this.biters) {
      if (biter.dead) {
        biter.corpseSeconds -= elapsedSeconds;
      } else {
        moveBiter(biter, elapsedSeconds);
      }
    }
    this.biters = this.biters.filter((biter: Biter): boolean => !biter.dead || biter.corpseSeconds > 0);
  }

  private fireTurrets(elapsedSeconds: number): void {
    for (const turret of this.turrets) {
      turret.flashSeconds -= elapsedSeconds;
      turret.cooldownSeconds -= elapsedSeconds;
      const preyBiter: Biter | null = preyOf(turret, this.biters);
      if (!preyBiter) {
        continue;
      }
      const turnAngle: number = turnGunTowards(turret, preyBiter, elapsedSeconds);
      if (turret.cooldownSeconds <= 0 && Math.abs(turnAngle) < AIM_TOLERANCE_ANGLE) {
        this.tracers.push(shoot(turret, preyBiter));
      }
    }
  }

  private fadeTracers(elapsedSeconds: number): void {
    for (const tracer of this.tracers) {
      tracer.secondsLeft -= elapsedSeconds;
    }
    this.tracers = this.tracers.filter((tracer: Tracer): boolean => tracer.secondsLeft > 0);
  }

  private draw(): void {
    const ground: Graphics = this.ground.clear();
    const air: Graphics = this.air.clear();
    for (const biter of this.biters) {
      drawBiter({ ground, air }, biter);
    }
    for (const tracer of this.tracers) {
      drawTracer(air, tracer);
    }
    for (const turret of this.turrets) {
      if (turret.flashSeconds > 0) {
        drawMuzzleFlash(air, turret);
      }
    }
  }
}
