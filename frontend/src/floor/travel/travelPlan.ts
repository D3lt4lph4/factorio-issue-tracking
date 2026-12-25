// Which items travel when the floor is shown, along which paths and when: the short slide into place on first load, and after a reload the trips between stations, onto the floor and into the chests.
// Pure TypeScript: it turns snapshots and layouts into travels; the scene only animates them. Every path's first point is where the item is before it travels.
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { FloorLayout } from "../layout/floorLayout";
import type { ItemLayout } from "../layout/line/lineLayout";
import type { Point } from "../layout/geometry";
import { pathLength } from "./pathPoint";
import { type ItemMove, snapshotDiff } from "./snapshotDiff";
import { SAME_PLACE_DISTANCE, travelPath, type TravelTarget } from "./travelPath";

export interface Travel {
  workItemId: number;
  /** In tiles; at least two points. */
  pathPoints: Point[];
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

const MS_PER_SECOND = 1000;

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
const ARRIVAL_RUN_LENGTH = 1.6;
/** How far before its station an item leaves the belt for its place in the machine on the first load. */
const TURN_LENGTH_BEFORE_STATION = 0.6;

function rowY(floorLayout: FloorLayout, lineKey: string): number | null {
  return floorLayout.rows.find((row) => row.lineKey === lineKey)?.y ?? null;
}

function durationOf(pathPoints: Point[]): number {
  return Math.min(TRAVEL_MAX_MS, Math.max(TRAVEL_MIN_MS, (pathLength(pathPoints) / TRAVEL_SPEED) * MS_PER_SECOND));
}

/** From left to right, then from top to bottom. */
function compareCentres(itemLayout: ItemLayout, otherItemLayout: ItemLayout): number {
  if (itemLayout.centre.x !== otherItemLayout.centre.x) {
    return itemLayout.centre.x - otherItemLayout.centre.x;
  }
  return itemLayout.centre.y - otherItemLayout.centre.y;
}

/** First load: each item slides a short way along its belt into its spot, from left to right of the floor. */
export function arrivalTravels(floorLayout: FloorLayout): Travel[] {
  const orderedItemLayouts = [...floorLayout.items].sort(compareCentres);
  const travels: Travel[] = [];
  orderedItemLayouts.forEach((itemLayout, index) => {
    const y = rowY(floorLayout, itemLayout.lineKey);
    if (y === null) {
      return;
    }
    let startX: number;
    if (itemLayout.on === "belt") {
      const beltLayout = floorLayout.belts.find((candidate) => candidate.lineKey === itemLayout.lineKey && candidate.stepLabel === itemLayout.stepLabel);
      startX = Math.max(beltLayout ? beltLayout.rect.x : itemLayout.centre.x - ARRIVAL_RUN_LENGTH, itemLayout.centre.x - ARRIVAL_RUN_LENGTH);
    } else {
      const stationLayout = floorLayout.stations.find((candidate) => candidate.lineKey === itemLayout.lineKey && candidate.step.label === itemLayout.stepLabel);
      startX = stationLayout ? stationLayout.rect.x - TURN_LENGTH_BEFORE_STATION : itemLayout.centre.x - ARRIVAL_RUN_LENGTH;
    }
    const turnX = itemLayout.on === "belt" ? itemLayout.centre.x : startX + TURN_LENGTH_BEFORE_STATION;
    travels.push({
      workItemId: itemLayout.item.work_item_id,
      pathPoints: [{ x: startX, y }, { x: turnX, y }, itemLayout.centre],
      delayMs: Math.min(ARRIVAL_STAGGER_MAX_MS, index * ARRIVAL_STAGGER_MS),
      durationMs: ARRIVAL_MS,
      leaves: false,
    });
  });
  return travels;
}

function spotTarget(itemLayout: ItemLayout): TravelTarget {
  return { kind: "spot", lineKey: itemLayout.lineKey, stepLabel: itemLayout.stepLabel, on: itemLayout.on, centrePoint: itemLayout.centre };
}

function targetOfMove(itemMove: ItemMove, nextItemLayouts: Map<number, ItemLayout>): TravelTarget | null {
  if (itemMove.arrival.kind !== "station") {
    return itemMove.arrival;
  }
  const itemLayout = nextItemLayouts.get(itemMove.workItemId);
  return itemLayout ? spotTarget(itemLayout) : null;
}

/** The items that did not move to another station but stand on another spot of theirs slide straight there. */
function slidesToNewSpots(
  previousItemLayouts: Map<number, ItemLayout>,
  nextItemLayouts: Map<number, ItemLayout>,
  movedWorkItemIds: Set<number>,
): Travel[] {
  const travels: Travel[] = [];
  for (const [workItemId, itemLayout] of nextItemLayouts) {
    const previousItemLayout = previousItemLayouts.get(workItemId);
    if (movedWorkItemIds.has(workItemId) || !previousItemLayout) {
      continue;
    }
    const shifted =
      Math.abs(previousItemLayout.centre.x - itemLayout.centre.x) > SAME_PLACE_DISTANCE ||
      Math.abs(previousItemLayout.centre.y - itemLayout.centre.y) > SAME_PLACE_DISTANCE;
    if (shifted) {
      travels.push({
        workItemId,
        pathPoints: [{ ...previousItemLayout.centre }, { ...itemLayout.centre }],
        delayMs: 0,
        durationMs: TRAVEL_MIN_MS,
        leaves: false,
      });
    }
  }
  return travels;
}

/**
 * After a reload. Items that stayed at their station but changed spot slide straight there.
 * An item whose station has no counterpart in the previous layout starts from its departure as the new layout draws it.
 */
export function reloadTravels(
  floorConfiguration: FloorConfiguration,
  previous: { floorSnapshot: FloorSnapshot; floorLayout: FloorLayout },
  next: { floorSnapshot: FloorSnapshot; floorLayout: FloorLayout },
): ReloadPlan {
  const { itemMoves, vanished } = snapshotDiff(floorConfiguration, previous.floorSnapshot, next.floorSnapshot);
  const previousItemLayouts = new Map(previous.floorLayout.items.map((itemLayout) => [itemLayout.item.work_item_id, itemLayout]));
  const nextItemLayouts = new Map(next.floorLayout.items.map((itemLayout) => [itemLayout.item.work_item_id, itemLayout]));
  const travels: Travel[] = [];
  const appear: number[] = [];
  const vanish = [...vanished];

  for (const itemMove of itemMoves) {
    const { workItemId, departure, arrival } = itemMove;
    const travelTarget = targetOfMove(itemMove, nextItemLayouts);
    const pathPoints = travelTarget ? travelPath(next.floorLayout, departure, travelTarget) : null;
    const leaves = arrival.kind !== "station";
    if (!pathPoints) {
      (leaves ? vanish : appear).push(workItemId);
      continue;
    }
    const previousItemLayout = previousItemLayouts.get(workItemId);
    if (previousItemLayout && departure.kind === "station") {
      // Leave from the spot the item held, not from the middle of its machine.
      pathPoints[0] = { x: previousItemLayout.centre.x, y: previousItemLayout.centre.y };
    }
    travels.push({
      workItemId,
      pathPoints,
      delayMs: Math.min(TRAVEL_STAGGER_MAX_MS, travels.length * TRAVEL_STAGGER_MS),
      durationMs: durationOf(pathPoints),
      leaves,
    });
  }

  const movedWorkItemIds = new Set(itemMoves.map((itemMove) => itemMove.workItemId));
  return { travels: [...travels, ...slidesToNewSpots(previousItemLayouts, nextItemLayouts, movedWorkItemIds)], appear, vanish };
}
