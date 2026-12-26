// Which items travel when the floor is shown, along which paths and when: the short slide into place on first load, and after a reload the trips between stations, onto the floor and into the chests.
// Pure TypeScript: it turns snapshots and layouts into travels; the scene only animates them. Every path's first point is where the item is before it travels.
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { FloorLayout } from "../layout/floorLayout";
import type { BeltLayout, StationLayout, WorkItemLayout, RowLayout } from "../layout/line/lineLayout";
import type { Point } from "../layout/geometry";
import { LinePart } from "../layout/line/LinePart";
import { ArrivalKind } from "./ArrivalKind";
import { DepartureKind } from "./DepartureKind";
import { pathLength } from "./pathPoint";
import { type SnapshotDiff, type WorkItemMove, snapshotDiff } from "./snapshotDiff";
import { SAME_PLACE_DISTANCE, travelPath, type TravelTarget } from "./travelPath";
import { TravelTargetKind } from "./TravelTargetKind";

export interface Travel {
  workItemId: number;
  /** In tiles; at least two points. */
  pathPoints: Point[];
  delayMs: number;
  durationMs: number;
  /** The item is no longer on the floor: it disappears into a chest at the end. */
  leaves: boolean;
}

/** A floor snapshot with its layout. */
export interface FloorSnapshotWithLayout {
  floorSnapshot: FloorSnapshot;
  floorLayout: FloorLayout;
}

export interface ReloadPlan {
  travels: Travel[];
  /** Items on the new floor that have no way along the belts: they appear in place. */
  appearingWorkItemIds: number[];
  /** Items gone from the floor with no chest to go to: they fade where they were. */
  vanishingWorkItemIds: number[];
}

const MS_PER_SECOND: number = 1000;

/** Tiles per second of a travelling item, and the bounds of a trip's duration. */
const TRAVEL_SPEED: number = 6;
const TRAVEL_MIN_MS: number = 600;
const TRAVEL_MAX_MS: number = 2600;
const TRAVEL_STAGGER_MS: number = 90;
const TRAVEL_STAGGER_MAX_MS: number = 1200;

const ARRIVAL_MS: number = 520;
const ARRIVAL_STAGGER_MS: number = 18;
const ARRIVAL_STAGGER_MAX_MS: number = 700;
/** How far upstream along its belt an item starts its first-load slide. */
const ARRIVAL_RUN_LENGTH: number = 1.6;
/** How far before its station an item leaves the belt for its place in the machine on the first load. */
const TURN_LENGTH_BEFORE_STATION: number = 0.6;

function rowY(floorLayout: FloorLayout, lineKey: string): number | null {
  return floorLayout.rows.find((row: RowLayout): boolean => row.lineKey === lineKey)?.y ?? null;
}

function durationOf(pathPoints: Point[]): number {
  return Math.min(TRAVEL_MAX_MS, Math.max(TRAVEL_MIN_MS, (pathLength(pathPoints) / TRAVEL_SPEED) * MS_PER_SECOND));
}

/** From left to right, then from top to bottom. */
function compareCentres(workItemLayout: WorkItemLayout, otherWorkItemLayout: WorkItemLayout): number {
  if (workItemLayout.centre.x !== otherWorkItemLayout.centre.x) {
    return workItemLayout.centre.x - otherWorkItemLayout.centre.x;
  }
  return workItemLayout.centre.y - otherWorkItemLayout.centre.y;
}

/** First load: each item slides a short way along its belt into its spot, from left to right of the floor. */
export function arrivalTravels(floorLayout: FloorLayout): Travel[] {
  const orderedWorkItemLayouts: WorkItemLayout[] = [...floorLayout.workItems].sort(compareCentres);
  const travels: Travel[] = [];
  orderedWorkItemLayouts.forEach((workItemLayout: WorkItemLayout, index: number): void => {
    const y: number | null = rowY(floorLayout, workItemLayout.lineKey);
    if (y === null) {
      return;
    }
    let startX: number;
    if (workItemLayout.on === LinePart.Belt) {
      const beltLayout: BeltLayout | undefined = floorLayout.belts.find((candidate: BeltLayout): boolean => candidate.lineKey === workItemLayout.lineKey && candidate.stepLabel === workItemLayout.stepLabel);
      startX = Math.max(beltLayout ? beltLayout.rect.x : workItemLayout.centre.x - ARRIVAL_RUN_LENGTH, workItemLayout.centre.x - ARRIVAL_RUN_LENGTH);
    } else {
      const stationLayout: StationLayout | undefined = floorLayout.stations.find((candidate: StationLayout): boolean => candidate.lineKey === workItemLayout.lineKey && candidate.step.label === workItemLayout.stepLabel);
      startX = stationLayout ? stationLayout.rect.x - TURN_LENGTH_BEFORE_STATION : workItemLayout.centre.x - ARRIVAL_RUN_LENGTH;
    }
    const turnX: number = workItemLayout.on === LinePart.Belt ? workItemLayout.centre.x : startX + TURN_LENGTH_BEFORE_STATION;
    travels.push({
      workItemId: workItemLayout.workItem.work_item_id,
      pathPoints: [{ x: startX, y }, { x: turnX, y }, workItemLayout.centre],
      delayMs: Math.min(ARRIVAL_STAGGER_MAX_MS, index * ARRIVAL_STAGGER_MS),
      durationMs: ARRIVAL_MS,
      leaves: false,
    });
  });
  return travels;
}

function spotTarget(workItemLayout: WorkItemLayout): TravelTarget {
  return { kind: TravelTargetKind.Spot, lineKey: workItemLayout.lineKey, stepLabel: workItemLayout.stepLabel, on: workItemLayout.on, centrePoint: workItemLayout.centre };
}

function targetOfMove(workItemMove: WorkItemMove, nextWorkItemLayouts: Map<number, WorkItemLayout>): TravelTarget | null {
  if (workItemMove.arrival.kind !== ArrivalKind.Station) {
    return workItemMove.arrival;
  }
  const workItemLayout: WorkItemLayout | undefined = nextWorkItemLayouts.get(workItemMove.workItemId);
  return workItemLayout ? spotTarget(workItemLayout) : null;
}

/** The items that did not move to another station but stand on another spot of theirs slide straight there. */
function slidesToNewSpots(
  previousWorkItemLayouts: Map<number, WorkItemLayout>,
  nextWorkItemLayouts: Map<number, WorkItemLayout>,
  movedWorkItemIds: Set<number>,
): Travel[] {
  const travels: Travel[] = [];
  for (const [workItemId, workItemLayout] of nextWorkItemLayouts) {
    const previousWorkItemLayout: WorkItemLayout | undefined = previousWorkItemLayouts.get(workItemId);
    if (movedWorkItemIds.has(workItemId) || !previousWorkItemLayout) {
      continue;
    }
    const shifted: boolean =
      Math.abs(previousWorkItemLayout.centre.x - workItemLayout.centre.x) > SAME_PLACE_DISTANCE ||
      Math.abs(previousWorkItemLayout.centre.y - workItemLayout.centre.y) > SAME_PLACE_DISTANCE;
    if (shifted) {
      travels.push({
        workItemId,
        pathPoints: [{ ...previousWorkItemLayout.centre }, { ...workItemLayout.centre }],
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
  previousSnapshot: FloorSnapshotWithLayout,
  nextSnapshot: FloorSnapshotWithLayout,
): ReloadPlan {
  const { workItemMoves, vanishedWorkItemIds }: SnapshotDiff = snapshotDiff(floorConfiguration, previousSnapshot.floorSnapshot, nextSnapshot.floorSnapshot);
  const previousWorkItemLayouts: Map<number, WorkItemLayout> = new Map(previousSnapshot.floorLayout.workItems.map((workItemLayout: WorkItemLayout): [number, WorkItemLayout] => [workItemLayout.workItem.work_item_id, workItemLayout]));
  const nextWorkItemLayouts: Map<number, WorkItemLayout> = new Map(nextSnapshot.floorLayout.workItems.map((workItemLayout: WorkItemLayout): [number, WorkItemLayout] => [workItemLayout.workItem.work_item_id, workItemLayout]));
  const travels: Travel[] = [];
  const appearingWorkItemIds: number[] = [];
  const vanishingWorkItemIds: number[] = [...vanishedWorkItemIds];

  for (const workItemMove of workItemMoves) {
    const { workItemId, departure, arrival }: WorkItemMove = workItemMove;
    const travelTarget: TravelTarget | null = targetOfMove(workItemMove, nextWorkItemLayouts);
    const pathPoints: Point[] | null = travelTarget ? travelPath(nextSnapshot.floorLayout, departure, travelTarget) : null;
    const leaves: boolean = arrival.kind !== ArrivalKind.Station;
    if (!pathPoints) {
      (leaves ? vanishingWorkItemIds : appearingWorkItemIds).push(workItemId);
      continue;
    }
    const previousWorkItemLayout: WorkItemLayout | undefined = previousWorkItemLayouts.get(workItemId);
    if (previousWorkItemLayout && departure.kind === DepartureKind.Station) {
      // Leave from the spot the item held, not from the middle of its machine.
      pathPoints[0] = { x: previousWorkItemLayout.centre.x, y: previousWorkItemLayout.centre.y };
    }
    travels.push({
      workItemId,
      pathPoints,
      delayMs: Math.min(TRAVEL_STAGGER_MAX_MS, travels.length * TRAVEL_STAGGER_MS),
      durationMs: durationOf(pathPoints),
      leaves,
    });
  }

  const movedWorkItemIds: Set<number> = new Set(workItemMoves.map((workItemMove: WorkItemMove): number => workItemMove.workItemId));
  return { travels: [...travels, ...slidesToNewSpots(previousWorkItemLayouts, nextWorkItemLayouts, movedWorkItemIds)], appearingWorkItemIds, vanishingWorkItemIds };
}
