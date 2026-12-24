// Which items travel when the floor is shown, along which paths and when: the short slide into place on first load, and after a reload the trips between stations, onto the floor and into the chests.
// Pure TypeScript: it turns snapshots and layouts into travels; the scene only animates them. Every path's first point is where the item is before it travels.
import type { Factory } from "../../api/generated/Factory";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { FloorLayout } from "../layout/floorLayout";
import type { ItemLayout } from "../layout/line/lineLayout";
import type { Point } from "../layout/geometry";
import { pathLength } from "./pathPoint";
import { snapshotDiff } from "./snapshotDiff";
import { travelPath, type TravelTarget } from "./travelPath";

export interface Travel {
  workItemId: number;
  /** In tiles; at least two points. */
  path: Point[];
  delayMs: number;
  durationMs: number;
  /** The item is no longer on the floor: it disappears into a chest at the end. */
  leaves: boolean;
}

export interface ReloadPlan {
  travels: Travel[];
  /** Items on the new floor that have no way along the belts: they appear in place. */
  appear: number[];
  /** Items gone from the floor with no chest to go to: they fade where they were. */
  vanish: number[];
}

/** Tiles per second of a travelling item, and the bounds of a trip's duration. */
const TRAVEL_SPEED = 6;
const TRAVEL_MIN_MS = 600;
const TRAVEL_MAX_MS = 2600;
const TRAVEL_STAGGER_MS = 90;
const TRAVEL_STAGGER_MAX_MS = 1200;

const ARRIVAL_MS = 520;
const ARRIVAL_STAGGER_MS = 18;
const ARRIVAL_STAGGER_MAX_MS = 700;
/** How far upstream along its belt an item starts its first-load slide. */
const ARRIVAL_RUN = 1.6;

function rowY(layout: FloorLayout, lineKey: string): number | null {
  return layout.rows.find((row) => row.lineKey === lineKey)?.y ?? null;
}

function durationOf(path: Point[]): number {
  return Math.min(TRAVEL_MAX_MS, Math.max(TRAVEL_MIN_MS, (pathLength(path) / TRAVEL_SPEED) * 1000));
}

/** First load: each item slides a short way along its belt into its spot, from left to right of the floor. */
export function arrivalTravels(layout: FloorLayout): Travel[] {
  const ordered = [...layout.items].sort((a, b) => a.centre.x - b.centre.x || a.centre.y - b.centre.y);
  const travels: Travel[] = [];
  ordered.forEach((placed, index) => {
    const y = rowY(layout, placed.lineKey);
    if (y === null) {
      return;
    }
    let entry: number;
    if (placed.on === "belt") {
      const belt = layout.belts.find((candidate) => candidate.lineKey === placed.lineKey && candidate.stepLabel === placed.stepLabel);
      entry = Math.max(belt ? belt.rect.x : placed.centre.x - ARRIVAL_RUN, placed.centre.x - ARRIVAL_RUN);
    } else {
      const station = layout.stations.find((candidate) => candidate.lineKey === placed.lineKey && candidate.step.label === placed.stepLabel);
      entry = station ? station.rect.x - 0.6 : placed.centre.x - ARRIVAL_RUN;
    }
    const along = placed.on === "belt" ? placed.centre.x : entry + 0.6;
    travels.push({
      workItemId: placed.item.work_item_id,
      path: [{ x: entry, y }, { x: along, y }, placed.centre],
      delayMs: Math.min(ARRIVAL_STAGGER_MAX_MS, index * ARRIVAL_STAGGER_MS),
      durationMs: ARRIVAL_MS,
      leaves: false,
    });
  });
  return travels;
}

function spotTarget(placed: ItemLayout): TravelTarget {
  return { kind: "spot", lineKey: placed.lineKey, stepLabel: placed.stepLabel, on: placed.on, centre: placed.centre };
}

/**
 * After a reload. Items that stayed at their station but changed spot slide straight there.
 * An item whose station has no counterpart in the previous layout starts from its departure as the new layout draws it.
 */
export function reloadTravels(
  factory: Factory,
  previous: { snapshot: FloorSnapshot; layout: FloorLayout },
  next: { snapshot: FloorSnapshot; layout: FloorLayout },
): ReloadPlan {
  const diff = snapshotDiff(factory, previous.snapshot, next.snapshot);
  const before = new Map(previous.layout.items.map((placed) => [placed.item.work_item_id, placed]));
  const after = new Map(next.layout.items.map((placed) => [placed.item.work_item_id, placed]));
  const travels: Travel[] = [];
  const appear: number[] = [];
  let stagger = 0;
  const add = (workItemId: number, path: Point[], leaves: boolean) => {
    travels.push({
      workItemId,
      path,
      delayMs: Math.min(TRAVEL_STAGGER_MAX_MS, stagger * TRAVEL_STAGGER_MS),
      durationMs: durationOf(path),
      leaves,
    });
    stagger += 1;
  };

  const moved = new Set<number>();
  for (const move of diff.moves) {
    moved.add(move.workItemId);
    let target: TravelTarget | null;
    if (move.to.kind === "station") {
      const placed = after.get(move.workItemId);
      target = placed ? spotTarget(placed) : null;
    } else {
      target = move.to;
    }
    const path = target ? travelPath(next.layout, move.from, target) : null;
    const leaves = move.to.kind !== "station";
    if (!path) {
      if (leaves) {
        diff.vanished.push(move.workItemId);
      } else {
        appear.push(move.workItemId);
      }
      continue;
    }
    const was = before.get(move.workItemId);
    if (was && move.from.kind === "station") {
      // Leave from the spot the item held, not from the middle of its machine.
      path[0] = { x: was.centre.x, y: was.centre.y };
    }
    add(move.workItemId, path, leaves);
  }

  for (const [workItemId, placed] of after) {
    const was = before.get(workItemId);
    if (moved.has(workItemId) || !was) {
      continue;
    }
    const shifted = Math.abs(was.centre.x - placed.centre.x) > 1e-6 || Math.abs(was.centre.y - placed.centre.y) > 1e-6;
    if (shifted) {
      travels.push({
        workItemId,
        path: [{ ...was.centre }, { ...placed.centre }],
        delayMs: 0,
        durationMs: TRAVEL_MIN_MS,
        leaves: false,
      });
    }
  }
  return { travels, appear, vanish: diff.vanished };
}
