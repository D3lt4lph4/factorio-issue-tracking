// Items travelling along their paths: started from a travel plan, advanced every frame without allocating, finished at once when the user skips.
// When a trip ends the item is handed back: to its place on the floor, or, for an item that left the floor, to be put away after sinking into its chest.
import type { Container } from "pixi.js";
import type { Point } from "../layout/geometry";
import type { Travel } from "../travel/travelPlan";
import { pathLength, pointAlong } from "../travel/pathPoint";
import { TILE } from "./floorPalette";
import type { WorkItem } from "./WorkItem";

interface Trip {
  drawnWorkItem: WorkItem;
  pathPoints: Point[];
  length: number;
  delayMs: number;
  durationMs: number;
  elapsedMs: number;
  leaves: boolean;
}

/** The share of a leaving trip at its end during which the item sinks into the chest. */
const SINK_SHARE: number = 0.18;
/** How much of its size an item has lost when it is wholly sunk. */
const SIZE_SHARE_LOST_BY_SINKING: number = 0.75;
/** A trip takes some time, so that the share of it that has passed can be told. */
const MIN_TRIP_DURATION_MS: number = 1;
/** An item speeds up until here and slows down after. */
const HALFWAY_SHARE: number = 0.5;

function ease(share: number): number {
  return share < HALFWAY_SHARE ? 2 * share * share : 1 - 2 * (1 - share) * (1 - share);
}

export class WorkItemTravel {
  private readonly trips: Trip[] = [];
  private readonly currentPoint: Point = { x: 0, y: 0 };

  constructor(
    private readonly layer: Container,
    private readonly onArrived: (drawnWorkItem: WorkItem) => void,
    private readonly onLeft: (drawnWorkItem: WorkItem) => void,
  ) {}

  get travelling(): boolean {
    return this.trips.length > 0;
  }

  send(drawnWorkItem: WorkItem, travel: Travel): void {
    this.cancel(drawnWorkItem);
    this.layer.addChild(drawnWorkItem);
    const trip: Trip = {
      drawnWorkItem,
      pathPoints: travel.pathPoints,
      length: pathLength(travel.pathPoints),
      delayMs: travel.delayMs,
      durationMs: Math.max(MIN_TRIP_DURATION_MS, travel.durationMs),
      elapsedMs: 0,
      leaves: travel.leaves,
    };
    this.trips.push(trip);
    this.move(trip, 0);
  }

  /** Stops the item's trip where it is, without handing it back. */
  cancel(drawnWorkItem: WorkItem): void {
    const index: number = this.trips.findIndex((trip: Trip): boolean => trip.drawnWorkItem === drawnWorkItem);
    if (index >= 0) {
      this.trips[index] = this.trips[this.trips.length - 1]!;
      this.trips.pop();
    }
  }

  private move(trip: Trip, tripShare: number): void {
    pointAlong(trip.pathPoints, ease(tripShare) * trip.length, this.currentPoint);
    trip.drawnWorkItem.position.set(this.currentPoint.x * TILE, this.currentPoint.y * TILE);
    if (trip.leaves) {
      const sinkShare: number = Math.max(0, (tripShare - (1 - SINK_SHARE)) / SINK_SHARE);
      trip.drawnWorkItem.scale.set(1 - SIZE_SHARE_LOST_BY_SINKING * sinkShare);
    }
  }

  advance(deltaMs: number): void {
    for (let index: number = this.trips.length - 1; index >= 0; index -= 1) {
      const trip: Trip = this.trips[index]!;
      trip.elapsedMs += deltaMs;
      const tripShare: number = Math.min(1, Math.max(0, (trip.elapsedMs - trip.delayMs) / trip.durationMs));
      this.move(trip, tripShare);
      if (tripShare >= 1) {
        this.trips[index] = this.trips[this.trips.length - 1]!;
        this.trips.pop();
        this.finish(trip);
      }
    }
  }

  /** Ends every trip at once, items at their destinations. */
  finishAll(): void {
    while (this.trips.length > 0) {
      const trip: Trip = this.trips.pop()!;
      this.move(trip, 1);
      this.finish(trip);
    }
  }

  private finish(trip: Trip): void {
    if (trip.leaves) {
      this.onLeft(trip.drawnWorkItem);
    } else {
      this.onArrived(trip.drawnWorkItem);
    }
  }
}
