// What changed for each work item between two floor snapshots: which items moved to another station, which were taken out of a storage,
// which entered the floor and where the ones that left went. Items coming into or leaving a storage are not moves: the tank's count shows them.
// Pure TypeScript: it compares snapshots only and knows nothing of positions on screen.
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";

/** Where a travelling item comes from: a station, the storage of a line (the item was started), or the start of a line for an item new on the floor. */
export type Departure =
  | { kind: "station"; lineKey: string; stepLabel: string }
  | { kind: "storage"; lineKey: string }
  | { kind: "line_start"; lineKey: string };

/** Where a travelling item goes: a station, the released chest of a line that ends, or an exit chest of a line. */
export type Arrival =
  | { kind: "station"; lineKey: string; stepLabel: string }
  | { kind: "released"; lineKey: string }
  | { kind: "exit"; lineKey: string; exitLabel: string };

export interface WorkItemMove {
  workItemId: number;
  departure: Departure;
  arrival: Arrival;
}

export interface SnapshotDiff {
  /** Items now at another station, new on the floor, or gone into a chest. */
  workItemMoves: WorkItemMove[];
  /** Items that left the floor without a chest counting them (closed elsewhere, label removed). */
  vanished: number[];
}

interface Place {
  lineKey: string;
  stepLabel: string;
}

function places(floorSnapshot: FloorSnapshot): Map<number, Place> {
  const placesByWorkItemId = new Map<number, Place>();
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
function storedIn(floorSnapshot: FloorSnapshot): Map<number, string> {
  const lineKeysByWorkItemId = new Map<number, string>();
  for (const lineFloor of floorSnapshot.line_floors) {
    for (const storedWorkItem of lineFloor.storage_floor?.stored_work_items ?? []) {
      lineKeysByWorkItemId.set(storedWorkItem.work_item_id, lineFloor.key);
    }
  }
  return lineKeysByWorkItemId;
}

/** The line that `ends_at` reached from `lineKey` by following `feeds`; null when the chain ends nowhere or loops. */
function endingLineOf(floorConfiguration: FloorConfiguration, lineKey: string): string | null {
  const seen = new Set<string>();
  let currentLine = floorConfiguration.lines.find((line) => line.key === lineKey);
  while (currentLine && !seen.has(currentLine.key)) {
    seen.add(currentLine.key);
    if (currentLine.destination.kind === "ends_at") {
      return currentLine.key;
    }
    const fed = currentLine.destination.line;
    currentLine = floorConfiguration.lines.find((line) => line.key === fed);
  }
  return null;
}

/** How many more items each exit (by line and label) and each line's released chest counts in the next snapshot than in the previous one. */
function increases(previousFloorSnapshot: FloorSnapshot, nextFloorSnapshot: FloorSnapshot): Map<string, number> {
  const budget = new Map<string, number>();
  for (const lineFloor of nextFloorSnapshot.line_floors) {
    const previousLineFloor = previousFloorSnapshot.line_floors.find((candidate) => candidate.key === lineFloor.key);
    for (const exitCount of lineFloor.exit_counts) {
      const previousWorkItemCount = previousLineFloor?.exit_counts.find((candidate) => candidate.label === exitCount.label)?.work_item_count ?? 0;
      budget.set(exitKey(lineFloor.key, exitCount.label), Math.max(0, exitCount.work_item_count - previousWorkItemCount));
    }
    budget.set(releasedKey(lineFloor.key), Math.max(0, lineFloor.released_work_item_count - (previousLineFloor?.released_work_item_count ?? 0)));
  }
  return budget;
}

const exitKey = (lineKey: string, label: string) => `exit ${lineKey} ${label}`;
const releasedKey = (lineKey: string) => `released ${lineKey}`;

function take(budget: Map<string, number>, key: string): boolean {
  const left = budget.get(key) ?? 0;
  if (left <= 0) {
    return false;
  }
  budget.set(key, left - 1);
  return true;
}

/**
 * Items that left are given to the chests whose counts went up: first an exit of their own line, then the released chest of the line their flow ends in.
 * Items at later stations are given out first, as they are the likelier to have been released.
 */
export function snapshotDiff(floorConfiguration: FloorConfiguration, previousFloorSnapshot: FloorSnapshot, nextFloorSnapshot: FloorSnapshot): SnapshotDiff {
  const previousPlaces = places(previousFloorSnapshot);
  const nextPlaces = places(nextFloorSnapshot);
  const storedBefore = storedIn(previousFloorSnapshot);
  const workItemMoves: WorkItemMove[] = [];
  const vanished: number[] = [];

  for (const [workItemId, place] of nextPlaces) {
    const previousPlace = previousPlaces.get(workItemId);
    const arrival: Arrival = { kind: "station", lineKey: place.lineKey, stepLabel: place.stepLabel };
    const storage = storedBefore.get(workItemId);
    if (!previousPlace && storage !== undefined) {
      workItemMoves.push({ workItemId, departure: { kind: "storage", lineKey: storage }, arrival });
    } else if (!previousPlace) {
      workItemMoves.push({ workItemId, departure: { kind: "line_start", lineKey: place.lineKey }, arrival });
    } else if (previousPlace.lineKey !== place.lineKey || previousPlace.stepLabel !== place.stepLabel) {
      workItemMoves.push({ workItemId, departure: { kind: "station", ...previousPlace }, arrival });
    }
  }

  const budget = increases(previousFloorSnapshot, nextFloorSnapshot);
  const left = [...previousPlaces].filter(([workItemId]) => !nextPlaces.has(workItemId)).reverse();
  for (const [workItemId, previousPlace] of left) {
    const departure: Departure = { kind: "station", ...previousPlace };
    const line = floorConfiguration.lines.find((candidate) => candidate.key === previousPlace.lineKey);
    const exit = line?.exits.find((candidate) => take(budget, exitKey(previousPlace.lineKey, candidate.label)));
    if (exit) {
      workItemMoves.push({ workItemId, departure, arrival: { kind: "exit", lineKey: previousPlace.lineKey, exitLabel: exit.label } });
      continue;
    }
    const ending = endingLineOf(floorConfiguration, previousPlace.lineKey);
    if (ending && take(budget, releasedKey(ending))) {
      workItemMoves.push({ workItemId, departure, arrival: { kind: "released", lineKey: ending } });
    } else {
      vanished.push(workItemId);
    }
  }
  return { workItemMoves, vanished };
}
