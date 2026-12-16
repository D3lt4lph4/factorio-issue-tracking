// The floor's defence, for show only: a wall around the base with a gate where a track crosses it, gun turrets on the margin
// inside the wall, and biters that come out of the dark,
// run at a turret and are shot down before or as they reach it. It reads nothing from the work items and nobody can tap it:
// it must stay a decoration, and never carry a figure.
import { Container, Graphics } from "pixi.js";
import type { FloorLayout } from "../layout/floorLayout";
import { defenceColour, TILE } from "./floorPalette";

/** Tiles between two turrets along an edge. */
const TURRET_SPACING = 9;
/** Tiles of bare ground shown around the floor so the fights are in view. */
export const DEFENCE_APRON = 6.5;
/** The wall's thickness, and the opening of a gate, in pixels. */
const WALL = 14;
const GATE = 2.6 * TILE;
const RANGE = 4.2 * TILE;
const REACH = 0.75 * TILE;
const SHOT_SECONDS = 0.14;
const TRACER_SECONDS = 0.07;
const CORPSE_SECONDS = 4;
const TURN_PER_SECOND = 9;

interface Turret {
  x: number;
  y: number;
  /** Unit vector pointing away from the floor: where its biters come from. */
  outX: number;
  outY: number;
  gun: Graphics;
  cooldown: number;
  flash: number;
}

interface Biter {
  x: number;
  y: number;
  heading: number;
  size: number;
  speed: number;
  health: number;
  target: Turret;
  dead: boolean;
  /** Seconds its remains stay on the ground once shot. */
  corpse: number;
  stride: number;
}

interface Tracer {
  fromX: number;
  fromY: number;
  toX: number;
  toY: number;
  left: number;
}

function turretSpots(width: number, height: number): { x: number; y: number; outX: number; outY: number }[] {
  const spots: { x: number; y: number; outX: number; outY: number }[] = [];
  const across = Math.max(1, Math.round(width / TURRET_SPACING));
  for (let index = 0; index <= across; index += 1) {
    const x = 0.5 + (index / across) * (width - 1);
    spots.push({ x, y: 0.5, outX: 0, outY: -1 }, { x, y: height - 0.5, outX: 0, outY: 1 });
  }
  const down = Math.max(1, Math.round(height / TURRET_SPACING));
  for (let index = 1; index < down; index += 1) {
    const y = 0.5 + (index / down) * (height - 1);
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
  /** Where the tracks cross the left and right walls: the centre of each gate, in pixels from the top. */
  private gateYs: number[] = [];
  private drawnFor = "";
  private turrets: Turret[] = [];
  private biters: Biter[] = [];
  private tracers: Tracer[] = [];
  private nextWave = 1;
  private width_ = 0;
  private height_ = 0;

  constructor(layout: FloorLayout) {
    super();
    this.addChild(this.ground, this.walls, this.gateLeaves, this.bases, this.guns, this.air);
    this.update(layout);
  }

  /** Turrets follow the floor's size; the biters on their way are dropped when it changes. */
  update(layout: FloorLayout): void {
    const resized = layout.width !== this.width_ || layout.height !== this.height_;
    this.width_ = layout.width;
    this.height_ = layout.height;
    this.drawWalls(layout);
    if (!resized) {
      return;
    }
    this.guns.removeChildren().forEach((gun) => gun.destroy());
    this.rest();
    const g = this.bases.clear();
    this.turrets = turretSpots(layout.width, layout.height).map((spot) => {
      const x = spot.x * TILE;
      const y = spot.y * TILE;
      g.circle(x + 2, y + 3, 15).fill({ color: 0x000000, alpha: 0.4 });
      g.circle(x, y, 15).fill(defenceColour.ring);
      g.circle(x, y, 12.5).fill(defenceColour.base);
      const gun = drawGun();
      gun.position.set(x, y);
      gun.rotation = Math.atan2(spot.outY, spot.outX);
      this.guns.addChild(gun);
      return { x, y, outX: spot.outX, outY: spot.outY, gun, cooldown: 0, flash: 0 };
    });
  }

  /** The wall around the floor, left open where a track crosses its left and right sides. */
  private drawWalls(layout: FloorLayout): void {
    const gateYs = layout.rails.map((rail) => (rail.rect.y + rail.rect.h / 2) * TILE);
    const drawnFor = JSON.stringify([layout.width, layout.height, gateYs]);
    if (drawnFor === this.drawnFor) {
      return;
    }
    this.drawnFor = drawnFor;
    this.gateYs = gateYs;
    const width = layout.width * TILE;
    const height = layout.height * TILE;
    const g = this.walls.clear();
    const block = (x: number, y: number, w: number, h: number) => {
      g.rect(x + 3, y + 4, w, h).fill({ color: 0x000000, alpha: 0.4 });
      g.rect(x, y, w, h).fill(defenceColour.wall);
      g.rect(x, y, w, Math.min(h, 3)).fill(defenceColour.wallLight);
    };
    block(-WALL, -WALL, width + 2 * WALL, WALL);
    block(-WALL, height, width + 2 * WALL, WALL);
    for (const x of [-WALL, width]) {
      let from = 0;
      for (const gateY of [...gateYs].sort((a, b) => a - b)) {
        block(x, from, WALL, gateY - GATE / 2 - from);
        // The posts of the gate.
        g.rect(x - 3, gateY - GATE / 2 - 8, WALL + 6, 8).fill(defenceColour.post);
        g.rect(x - 3, gateY + GATE / 2, WALL + 6, 8).fill(defenceColour.post);
        from = gateY + GATE / 2;
      }
      block(x, from, WALL, height - from);
    }
    // The joints between the wall's segments.
    for (let x = 0; x < width; x += TILE) {
      g.rect(x, -WALL, 1, WALL).fill({ color: 0x000000, alpha: 0.3 });
      g.rect(x, height, 1, WALL).fill({ color: 0x000000, alpha: 0.3 });
    }
    this.setGates([]);
  }

  /**
   * How open the gates are, 0 (closed) to 1, in pairs per track: the one in the left wall, then the one in the right wall.
   * A missing value is a closed gate. The two leaves of a gate slide apart along the wall.
   */
  setGates(openings: number[]): void {
    const g = this.gateLeaves.clear();
    const width = this.width_ * TILE;
    this.gateYs.forEach((gateY, track) => {
      [-WALL, width].forEach((x, side) => {
        const open = openings[track * 2 + side] ?? 0;
        const leaf = (GATE / 2) * (1 - open);
        if (leaf < 1) {
          return;
        }
        g.rect(x + 2, gateY - GATE / 2, WALL - 4, leaf).fill(defenceColour.gate);
        g.rect(x + 2, gateY + GATE / 2 - leaf, WALL - 4, leaf).fill(defenceColour.gate);
        g.rect(x + 2, gateY - GATE / 2 + leaf - 3, WALL - 4, 3).fill(defenceColour.gateEdge);
        g.rect(x + 2, gateY + GATE / 2 - leaf, WALL - 4, 3).fill(defenceColour.gateEdge);
      });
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
        heading: 0,
        size,
        speed: (1.6 + Math.random() * 1.6) * TILE,
        health: Math.round(1 + size * 3),
        target: turret,
        dead: false,
        corpse: CORPSE_SECONDS,
        stride: Math.random() * 6,
      });
    }
  }

  advance(deltaMs: number): void {
    const dt = Math.min(deltaMs, 100) / 1000;
    this.nextWave -= dt;
    if (this.nextWave <= 0) {
      this.nextWave = 0.2 + Math.random() * 0.7;
      if (this.biters.length < this.turrets.length * 8) {
        this.sendWave();
      }
    }

    for (const biter of this.biters) {
      if (biter.dead) {
        biter.corpse -= dt;
        continue;
      }
      const dx = biter.target.x - biter.x;
      const dy = biter.target.y - biter.y;
      const distance = Math.hypot(dx, dy);
      biter.heading = Math.atan2(dy, dx);
      biter.stride += dt * 14;
      if (distance > REACH) {
        const weave = Math.sin(biter.stride * 0.35) * 0.35;
        biter.x += Math.cos(biter.heading + weave) * biter.speed * dt;
        biter.y += Math.sin(biter.heading + weave) * biter.speed * dt;
      }
    }
    this.biters = this.biters.filter((biter) => !biter.dead || biter.corpse > 0);

    for (const turret of this.turrets) {
      turret.flash -= dt;
      turret.cooldown -= dt;
      let prey: Biter | null = null;
      let nearest = RANGE;
      for (const biter of this.biters) {
        if (biter.dead) {
          continue;
        }
        const distance = Math.hypot(biter.x - turret.x, biter.y - turret.y);
        if (distance < nearest) {
          nearest = distance;
          prey = biter;
        }
      }
      if (!prey) {
        continue;
      }
      const aim = Math.atan2(prey.y - turret.y, prey.x - turret.x);
      const turn = Math.atan2(Math.sin(aim - turret.gun.rotation), Math.cos(aim - turret.gun.rotation));
      turret.gun.rotation += Math.max(-TURN_PER_SECOND * dt, Math.min(TURN_PER_SECOND * dt, turn));
      if (turret.cooldown <= 0 && Math.abs(turn) < 0.3) {
        turret.cooldown = SHOT_SECONDS;
        turret.flash = TRACER_SECONDS;
        const muzzle = 20;
        this.tracers.push({
          fromX: turret.x + Math.cos(turret.gun.rotation) * muzzle,
          fromY: turret.y + Math.sin(turret.gun.rotation) * muzzle,
          toX: prey.x + (Math.random() - 0.5) * 6,
          toY: prey.y + (Math.random() - 0.5) * 6,
          left: TRACER_SECONDS,
        });
        prey.health -= 1;
        if (prey.health <= 0) {
          prey.dead = true;
        }
      }
    }
    for (const tracer of this.tracers) {
      tracer.left -= dt;
    }
    this.tracers = this.tracers.filter((tracer) => tracer.left > 0);
    this.draw();
  }

  private draw(): void {
    const ground = this.ground.clear();
    const air = this.air.clear();
    for (const biter of this.biters) {
      const r = 9 * biter.size;
      if (biter.dead) {
        const alpha = Math.min(1, biter.corpse / 1.5) * 0.8;
        ground.circle(biter.x, biter.y, r * 1.5).fill({ color: defenceColour.blood, alpha: alpha * 0.7 });
        ground.circle(biter.x + r * 0.9, biter.y - r * 0.5, r * 0.6).fill({ color: defenceColour.blood, alpha: alpha * 0.7 });
        ground.circle(biter.x, biter.y, r * 0.8).fill({ color: defenceColour.biterDark, alpha });
        continue;
      }
      const cos = Math.cos(biter.heading);
      const sin = Math.sin(biter.heading);
      // Three pairs of legs swinging in turn, then the abdomen, the body and the head with its two mandibles.
      for (let pair = -1; pair <= 1; pair += 1) {
        const swing = Math.sin(biter.stride + pair * 2) * r * 0.35;
        const rootX = biter.x + cos * pair * r * 0.55;
        const rootY = biter.y + sin * pair * r * 0.55;
        air
          .moveTo(rootX - sin * r * 1.5 + cos * swing, rootY + cos * r * 1.5 + sin * swing)
          .lineTo(rootX, rootY)
          .lineTo(rootX + sin * r * 1.5 - cos * swing, rootY - cos * r * 1.5 - sin * swing);
      }
      air.stroke({ width: 1.6 * biter.size, color: defenceColour.biterDark });
      air.circle(biter.x - cos * r * 0.9, biter.y - sin * r * 0.9, r * 0.75).fill(defenceColour.biterDark);
      air.circle(biter.x, biter.y, r * 0.85).fill(defenceColour.biter);
      air.circle(biter.x + cos * r * 0.95, biter.y + sin * r * 0.95, r * 0.55).fill(defenceColour.biterLight);
      air
        .moveTo(biter.x + cos * r * 1.3 - sin * r * 0.35, biter.y + sin * r * 1.3 + cos * r * 0.35)
        .lineTo(biter.x + cos * r * 1.85 - sin * r * 0.12, biter.y + sin * r * 1.85 + cos * r * 0.12)
        .moveTo(biter.x + cos * r * 1.3 + sin * r * 0.35, biter.y + sin * r * 1.3 - cos * r * 0.35)
        .lineTo(biter.x + cos * r * 1.85 + sin * r * 0.12, biter.y + sin * r * 1.85 - cos * r * 0.12)
        .stroke({ width: 1.6 * biter.size, color: defenceColour.biterDark });
    }
    for (const tracer of this.tracers) {
      air.moveTo(tracer.fromX, tracer.fromY).lineTo(tracer.toX, tracer.toY).stroke({ width: 1.5, color: defenceColour.tracer, alpha: 0.9 });
      air.circle(tracer.toX, tracer.toY, 2.5).fill({ color: defenceColour.flash, alpha: 0.9 });
    }
    for (const turret of this.turrets) {
      if (turret.flash > 0) {
        air
          .circle(turret.x + Math.cos(turret.gun.rotation) * 22, turret.y + Math.sin(turret.gun.rotation) * 22, 5)
          .fill({ color: defenceColour.flash, alpha: 0.85 });
      }
    }
  }
}
