// Items travelling along their paths: started from a travel plan, advanced every frame without allocating, finished at once when the user skips.
// When a trip ends the item is handed back: to its place on the floor, or, for an item that left the floor, to be put away after sinking into its chest.
import type { Container } from "pixi.js";
import type { Point } from "../layout/geometry";
import type { Travel } from "../travel/travelPlan";
import { pathLength, pointAlong } from "../travel/pathPoint";
import { TILE } from "./floorPalette";
import type { Item } from "./Item";

interface Trip {
  item: Item;
  path: Point[];
  length: number;
  delayMs: number;
  durationMs: number;
  elapsedMs: number;
  leaves: boolean;
}

/** The share of a leaving trip at its end during which the item sinks into the chest. */
const SINK = 0.18;

function ease(t: number): number {
  return t < 0.5 ? 2 * t * t : 1 - 2 * (1 - t) * (1 - t);
}

export class ItemTravel {
  private readonly trips: Trip[] = [];
  private readonly at: Point = { x: 0, y: 0 };

  constructor(
    private readonly layer: Container,
    private readonly onArrived: (item: Item) => void,
    private readonly onLeft: (item: Item) => void,
  ) {}

  get travelling(): boolean {
    return this.trips.length > 0;
  }

  isTravelling(item: Item): boolean {
    return this.trips.some((trip) => trip.item === item);
  }

  /** Where the item is now, in tiles. */
  static positionOf(item: Item): Point {
    return { x: item.position.x / TILE, y: item.position.y / TILE };
  }

  send(item: Item, travel: Travel): void {
    this.cancel(item);
    this.layer.addChild(item);
    const trip: Trip = {
      item,
      path: travel.path,
      length: pathLength(travel.path),
      delayMs: travel.delayMs,
      durationMs: Math.max(1, travel.durationMs),
      elapsedMs: 0,
      leaves: travel.leaves,
    };
    this.trips.push(trip);
    this.move(trip, 0);
  }

  /** Stops the item's trip where it is, without handing it back. */
  cancel(item: Item): void {
    const index = this.trips.findIndex((trip) => trip.item === item);
    if (index >= 0) {
      this.trips[index] = this.trips[this.trips.length - 1]!;
      this.trips.pop();
    }
  }

  private move(trip: Trip, t: number): void {
    pointAlong(trip.path, ease(t) * trip.length, this.at);
    trip.item.position.set(this.at.x * TILE, this.at.y * TILE);
    if (trip.leaves) {
      const sink = Math.max(0, (t - (1 - SINK)) / SINK);
      trip.item.scale.set(1 - 0.75 * sink);
    }
  }

  advance(deltaMs: number): void {
    for (let index = this.trips.length - 1; index >= 0; index -= 1) {
      const trip = this.trips[index]!;
      trip.elapsedMs += deltaMs;
      const t = Math.min(1, Math.max(0, (trip.elapsedMs - trip.delayMs) / trip.durationMs));
      this.move(trip, t);
      if (t >= 1) {
        this.trips[index] = this.trips[this.trips.length - 1]!;
        this.trips.pop();
        this.finish(trip);
      }
    }
  }

  /** Ends every trip at once, items at their destinations. */
  finishAll(): void {
    while (this.trips.length > 0) {
      const trip = this.trips.pop()!;
      this.move(trip, 1);
      this.finish(trip);
    }
  }

  private finish(trip: Trip): void {
    if (trip.leaves) {
      this.onLeft(trip.item);
    } else {
      this.onArrived(trip.item);
    }
  }
}
