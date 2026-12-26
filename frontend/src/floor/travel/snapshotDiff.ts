// What changed for each work item between two floor snapshots: which items moved to another station, which were taken out of a storage,
// which entered the floor and where the ones that left went. Items coming into or leaving a storage are not moves: the tank's count shows them.
// Pure TypeScript: it compares snapshots only and knows nothing of positions on screen.
import type { Exit } from "../../api/generated/Exit";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { Line } from "../../api/generated/Line";
import type { LineFloor } from "../../api/generated/LineFloor";
import { LineDestinationKind } from "../../api/servedList/LineDestinationKind";
import { ArrivalKind } from "./ArrivalKind";
import { DepartureKind } from "./DepartureKind";
import type { ExitCount } from "../../api/generated/ExitCount";

/** Where a travelling item comes from: a station, the storage of a line (the item was started), or the start of a line for an item new on the floor. */
export type Departure =
  | { kind: typeof DepartureKind.Station; lineKey: string; stepLabel: string }
  | { kind: typeof DepartureKind.Storage; lineKey: string }
  | { kind: typeof DepartureKind.LineStart; lineKey: string };

/** Where a travelling item goes: a station, the released chest of a line that ends, or an exit chest of a line. */
export type Arrival =
  | { kind: typeof ArrivalKind.Station; lineKey: string; stepLabel: string }
  | { kind: typeof ArrivalKind.Released; lineKey: string }
  | { kind: typeof ArrivalKind.Exit; lineKey: string; exitLabel: string };

export interface WorkItemMove {
  workItemId: number;
  departure: Departure;
  arrival: Arrival;
}

export interface SnapshotDiff {
  /** Items now at another station, new on the floor, or gone into a chest. */
  workItemMoves: WorkItemMove[];
  /** Items that left the floor without a chest counting them (closed elsewhere, label removed). */
  vanishedWorkItemIds: number[];
}

interface Place {
  lineKey: string;
  stepLabel: string;
}

function places(floorSnapshot: FloorSnapshot): Map<number, Place> {
  const placesByWorkItemId: Map<number, Place> = new Map();
  for (const lineFloor of floorSnapshot.line_floors) {
    for (const stationFloor of lineFloor.station_floors) {
      for (const floorWorkItem of stationFloor.floor_work_items) {
        placesByWorkItemId.set(floorWorkItem.work_item_id, { lineKey: lineFloor.key, stepLabel: stationFloor.step_label });
      }
    }
  }
  return placesByWorkItemId;
}

/** The line whose storage holds each stored item. */
function storageLineKeys(floorSnapshot: FloorSnapshot): Map<number, string> {
  const lineKeysByWorkItemId: Map<number, string> = new Map();
  for (const lineFloor of floorSnapshot.line_floors) {
    for (const storedWorkItem of lineFloor.storage_floor?.stored_work_items ?? []) {
      lineKeysByWorkItemId.set(storedWorkItem.work_item_id, lineFloor.key);
    }
  }
  return lineKeysByWorkItemId;
}

/** The line that `ends_at` reached from `lineKey` by following `feeds`; null when the chain ends nowhere or loops. */
function endingLineKeyOf(floorConfiguration: FloorConfiguration, lineKey: string): string | null {
  const followedLineKeys: Set<string> = new Set();
  let currentLine: Line | undefined = floorConfiguration.lines.find((line: Line): boolean => line.key === lineKey);
  while (currentLine && !followedLineKeys.has(currentLine.key)) {
    followedLineKeys.add(currentLine.key);
    if (currentLine.destination.kind === LineDestinationKind.EndsAt) {
      return currentLine.key;
    }
    const fedLineKey: string = currentLine.destination.line_key;
    currentLine = floorConfiguration.lines.find((line: Line): boolean => line.key === fedLineKey);
  }
  return null;
}

/** How many more items each exit (by line and label) and each line's released chest counts in the next snapshot than in the previous one. */
function countIncreases(previousFloorSnapshot: FloorSnapshot, nextFloorSnapshot: FloorSnapshot): Map<string, number> {
  const remainingCountIncreases: Map<string, number> = new Map();
  for (const lineFloor of nextFloorSnapshot.line_floors) {
    const previousLineFloor: LineFloor | undefined = previousFloorSnapshot.line_floors.find((candidate: LineFloor): boolean => candidate.key === lineFloor.key);
    for (const exitCount of lineFloor.exit_counts) {
      const previousWorkItemCount: number = previousLineFloor?.exit_counts.find((candidate: ExitCount): boolean => candidate.label === exitCount.label)?.work_item_count ?? 0;
      remainingCountIncreases.set(exitKey(lineFloor.key, exitCount.label), Math.max(0, exitCount.work_item_count - previousWorkItemCount));
    }
    remainingCountIncreases.set(releasedKey(lineFloor.key), Math.max(0, lineFloor.released_work_item_count - (previousLineFloor?.released_work_item_count ?? 0)));
  }
  return remainingCountIncreases;
}

const exitKey = (lineKey: string, label: string): string => `exit ${lineKey} ${label}`;
const releasedKey = (lineKey: string): string => `released ${lineKey}`;

function takeCountIncrease(remainingCountIncreases: Map<string, number>, key: string): boolean {
  const remainingIncreaseCount: number = remainingCountIncreases.get(key) ?? 0;
  if (remainingIncreaseCount <= 0) {
    return false;
  }
  remainingCountIncreases.set(key, remainingIncreaseCount - 1);
  return true;
}

/**
 * Items that left are given to the chests whose counts went up: first an exit of their own line, then the released chest of the line their flow ends in.
 * Items at later stations are given out first, as they are the likelier to have been released.
 */
export function snapshotDiff(floorConfiguration: FloorConfiguration, previousFloorSnapshot: FloorSnapshot, nextFloorSnapshot: FloorSnapshot): SnapshotDiff {
  const previousPlaces: Map<number, Place> = places(previousFloorSnapshot);
  const nextPlaces: Map<number, Place> = places(nextFloorSnapshot);
  const storageLineKeysBefore: Map<number, string> = storageLineKeys(previousFloorSnapshot);
  const workItemMoves: WorkItemMove[] = [];
  const vanishedWorkItemIds: number[] = [];

  for (const [workItemId, place] of nextPlaces) {
    const previousPlace: Place | undefined = previousPlaces.get(workItemId);
    const arrival: Arrival = { kind: ArrivalKind.Station, lineKey: place.lineKey, stepLabel: place.stepLabel };
    const storageLineKey: string | undefined = storageLineKeysBefore.get(workItemId);
    if (!previousPlace && storageLineKey !== undefined) {
      workItemMoves.push({ workItemId, departure: { kind: DepartureKind.Storage, lineKey: storageLineKey }, arrival });
    } else if (!previousPlace) {
      workItemMoves.push({ workItemId, departure: { kind: DepartureKind.LineStart, lineKey: place.lineKey }, arrival });
    } else if (previousPlace.lineKey !== place.lineKey || previousPlace.stepLabel !== place.stepLabel) {
      workItemMoves.push({ workItemId, departure: { kind: DepartureKind.Station, ...previousPlace }, arrival });
    }
  }

  const remainingCountIncreases: Map<string, number> = countIncreases(previousFloorSnapshot, nextFloorSnapshot);
  const departedPlaces: [number, Place][] = [...previousPlaces].filter(([workItemId]: [number, Place]): boolean => !nextPlaces.has(workItemId)).reverse();
  for (const [workItemId, previousPlace] of departedPlaces) {
    const departure: Departure = { kind: DepartureKind.Station, ...previousPlace };
    const line: Line | undefined = floorConfiguration.lines.find((candidate: Line): boolean => candidate.key === previousPlace.lineKey);
    const exit: Exit | undefined = line?.exits.find((candidate: Exit): boolean => takeCountIncrease(remainingCountIncreases, exitKey(previousPlace.lineKey, candidate.label)));
    if (exit) {
      workItemMoves.push({ workItemId, departure, arrival: { kind: ArrivalKind.Exit, lineKey: previousPlace.lineKey, exitLabel: exit.label } });
      continue;
    }
    const endingLineKey: string | null = endingLineKeyOf(floorConfiguration, previousPlace.lineKey);
    if (endingLineKey && takeCountIncrease(remainingCountIncreases, releasedKey(endingLineKey))) {
      workItemMoves.push({ workItemId, departure, arrival: { kind: ArrivalKind.Released, lineKey: endingLineKey } });
    } else {
      vanishedWorkItemIds.push(workItemId);
    }
  }
  return { workItemMoves, vanishedWorkItemIds };
}
