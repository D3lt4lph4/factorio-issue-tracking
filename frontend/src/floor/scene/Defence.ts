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
    const x = 0.5 + (index / acrossCount) * (width - 1);
    spots.push({ x, y: 0.5, outX: 0, outY: -1 }, { x, y: height - 0.5, outX: 0, outY: 1 });
  }
  const downCount = Math.max(1, Math.round(height / TURRET_DISTANCE));
  for (let index = 1; index < downCount; index += 1) {
    const y = 0.5 + (index / downCount) * (height - 1);
    spots.push({ x: 0.5, y, outX: -1, outY: 0 }, { x: width - 0.5, y, outX: 1, outY: 0 });
  }
  return spots;
}

function drawGun(): Graphics {
  const g = new Graphics();
  // Pointing east: two barrels, the gun's body and its hatch.
  g.rect(4, -5, 15, 3).fill(defenceColour.barrel);
  g.rect(4, 2, 15, 3).fill(defenceColour.barrel);
  g.rect(17, -5.5, 3, 4).fill(defenceColour.ring);
  g.rect(17, 1.5, 3, 4).fill(defenceColour.ring);
  g.roundRect(-9, -8, 16, 16, 4).fill(defenceColour.gun);
  g.roundRect(-6, -5, 8, 10, 2).fill(defenceColour.gunLight);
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
  private secondsToNextWave = 1;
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
      g.circle(x + 2, y + 3, 15).fill({ color: 0x000000, alpha: 0.4 });
      g.circle(x, y, 15).fill(defenceColour.ring);
      g.circle(x, y, 12.5).fill(defenceColour.base);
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
      g.rect(left + 3, top + 4, width, height).fill({ color: 0x000000, alpha: 0.4 });
      g.rect(left, top, width, height).fill(defenceColour.wall);
      g.rect(left, top, width, Math.min(height, 3)).fill(defenceColour.wallLight);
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
          // The posts of the gate.
          for (const postPosition of [centrePosition - GATE_LENGTH / 2 - 8, centrePosition + GATE_LENGTH / 2]) {
            inWall(g, level, { along: postPosition, across: across - 3, length: 8, thickness: WALL_THICKNESS + 6 }).fill(defenceColour.post);
          }
          fromPosition = centrePosition + GATE_LENGTH / 2;
        }
        piece(fromPosition, level ? left + width + WALL_THICKNESS : top + height);
        if (level) {
          // The joints between the wall's segments.
          for (let x = left; x < left + width; x += TILE) {
            if (openings.every((centre) => Math.abs(x - centre) > GATE_LENGTH / 2 + 8)) {
              g.rect(x, across, 1, WALL_THICKNESS).fill({ color: 0x000000, alpha: 0.3 });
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
      if (leafLength < 1) {
        return;
      }
      const slab = (fromPosition: number, length: number, colour: number) => inWall(g, level, { along: fromPosition, across: across + 2, length, thickness: WALL_THICKNESS - 4 }).fill(colour);
      slab(along - GATE_LENGTH / 2, leafLength, defenceColour.gate);
      slab(along + GATE_LENGTH / 2 - leafLength, leafLength, defenceColour.gate);
      slab(along - GATE_LENGTH / 2 + leafLength - 3, 3, defenceColour.gateEdge);
      slab(along + GATE_LENGTH / 2 - leafLength, 3, defenceColour.gateEdge);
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
    const count = 3 + Math.floor(Math.random() * 6);
    const distance = (7 + Math.random() * 3) * TILE;
    const along = (Math.random() - 0.5) * 8 * TILE;
    for (let index = 0; index < count; index += 1) {
      const size = 0.7 + Math.random() * 0.7;
      this.biters.push({
        x: turret.x + turret.outX * distance - turret.outY * along + (Math.random() - 0.5) * 4 * TILE,
        y: turret.y + turret.outY * distance + turret.outX * along + (Math.random() - 0.5) * 4 * TILE,
        headingAngle: 0,
        size,
        speed: (1.6 + Math.random() * 1.6) * TILE,
        health: Math.round(1 + size * 3),
        targetTurret: turret,
        dead: false,
        corpseSeconds: CORPSE_SECONDS,
        strideAngle: Math.random() * 6,
      });
    }
  }

  advance(deltaMs: number): void {
    const elapsedSeconds = Math.min(deltaMs, 100) / 1000;
    this.secondsToNextWave -= elapsedSeconds;
    if (this.secondsToNextWave <= 0) {
      this.secondsToNextWave = 0.2 + Math.random() * 0.7;
      if (this.biters.length < this.turrets.length * 8) {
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
      biter.strideAngle += elapsedSeconds * 14;
      if (distance > REACH_DISTANCE) {
        const weaveAngle = Math.sin(biter.strideAngle * 0.35) * 0.35;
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
      if (turret.cooldownSeconds <= 0 && Math.abs(turnAngle) < 0.3) {
        turret.cooldownSeconds = SHOT_SECONDS;
        turret.flashSeconds = TRACER_SECONDS;
        const muzzleDistance = 20;
        this.tracers.push({
          fromX: turret.x + Math.cos(turret.gun.rotation) * muzzleDistance,
          fromY: turret.y + Math.sin(turret.gun.rotation) * muzzleDistance,
          toX: preyBiter.x + (Math.random() - 0.5) * 6,
          toY: preyBiter.y + (Math.random() - 0.5) * 6,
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
      const radius = 9 * biter.size;
      if (biter.dead) {
        const alpha = Math.min(1, biter.corpseSeconds / 1.5) * 0.8;
        ground.circle(biter.x, biter.y, radius * 1.5).fill({ color: defenceColour.blood, alpha: alpha * 0.7 });
        ground.circle(biter.x + radius * 0.9, biter.y - radius * 0.5, radius * 0.6).fill({ color: defenceColour.blood, alpha: alpha * 0.7 });
        ground.circle(biter.x, biter.y, radius * 0.8).fill({ color: defenceColour.biterDark, alpha });
        continue;
      }
      const cos = Math.cos(biter.headingAngle);
      const sin = Math.sin(biter.headingAngle);
      // Three pairs of legs swinging in turn, then the abdomen, the body and the head with its two mandibles.
      for (let legPairIndex = -1; legPairIndex <= 1; legPairIndex += 1) {
        const swingDistance = Math.sin(biter.strideAngle + legPairIndex * 2) * radius * 0.35;
        const rootX = biter.x + cos * legPairIndex * radius * 0.55;
        const rootY = biter.y + sin * legPairIndex * radius * 0.55;
        air
          .moveTo(rootX - sin * radius * 1.5 + cos * swingDistance, rootY + cos * radius * 1.5 + sin * swingDistance)
          .lineTo(rootX, rootY)
          .lineTo(rootX + sin * radius * 1.5 - cos * swingDistance, rootY - cos * radius * 1.5 - sin * swingDistance);
      }
      air.stroke({ width: 1.6 * biter.size, color: defenceColour.biterDark });
      air.circle(biter.x - cos * radius * 0.9, biter.y - sin * radius * 0.9, radius * 0.75).fill(defenceColour.biterDark);
      air.circle(biter.x, biter.y, radius * 0.85).fill(defenceColour.biter);
      air.circle(biter.x + cos * radius * 0.95, biter.y + sin * radius * 0.95, radius * 0.55).fill(defenceColour.biterLight);
      air
        .moveTo(biter.x + cos * radius * 1.3 - sin * radius * 0.35, biter.y + sin * radius * 1.3 + cos * radius * 0.35)
        .lineTo(biter.x + cos * radius * 1.85 - sin * radius * 0.12, biter.y + sin * radius * 1.85 + cos * radius * 0.12)
        .moveTo(biter.x + cos * radius * 1.3 + sin * radius * 0.35, biter.y + sin * radius * 1.3 - cos * radius * 0.35)
        .lineTo(biter.x + cos * radius * 1.85 + sin * radius * 0.12, biter.y + sin * radius * 1.85 - cos * radius * 0.12)
        .stroke({ width: 1.6 * biter.size, color: defenceColour.biterDark });
    }
    for (const tracer of this.tracers) {
      air.moveTo(tracer.fromX, tracer.fromY).lineTo(tracer.toX, tracer.toY).stroke({ width: 1.5, color: defenceColour.tracer, alpha: 0.9 });
      air.circle(tracer.toX, tracer.toY, 2.5).fill({ color: defenceColour.flash, alpha: 0.9 });
    }
    for (const turret of this.turrets) {
      if (turret.flashSeconds > 0) {
        air
          .circle(turret.x + Math.cos(turret.gun.rotation) * 22, turret.y + Math.sin(turret.gun.rotation) * 22, 5)
          .fill({ color: defenceColour.flash, alpha: 0.85 });
      }
    }
  }
}
