// What changed for each work item between two floor snapshots: which items moved to another station, which were taken out of a storage,
// which entered the floor and where the ones that left went. Items coming into or leaving a storage are not moves: the tank's count shows them.
// Pure TypeScript: it compares snapshots only and knows nothing of positions on screen.
import type { Factory } from "../../api/generated/Factory";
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

export interface ItemMove {
  workItemId: number;
  from: Departure;
  to: Arrival;
}

export interface SnapshotDiff {
  /** Items now at another station, new on the floor, or gone into a chest. */
  moves: ItemMove[];
  /** Items that left the floor without a chest counting them (closed elsewhere, label removed). */
  vanished: number[];
}

interface Place {
  lineKey: string;
  stepLabel: string;
}

function places(snapshot: FloorSnapshot): Map<number, Place> {
  const found = new Map<number, Place>();
  for (const line of snapshot.line_floors) {
    for (const station of line.station_floors) {
      for (const item of station.floor_items) {
        found.set(item.work_item_id, { lineKey: line.key, stepLabel: station.step_label });
      }
    }
  }
  return found;
}

/** The line whose storage holds each stored item. */
function storedIn(snapshot: FloorSnapshot): Map<number, string> {
  const found = new Map<number, string>();
  for (const line of snapshot.line_floors) {
    for (const item of line.storage_floor?.stored_items ?? []) {
      found.set(item.work_item_id, line.key);
    }
  }
  return found;
}

/** The line that `ends_at` reached from `lineKey` by following `feeds`; null when the chain ends nowhere or loops. */
function endingLineOf(factory: Factory, lineKey: string): string | null {
  const seen = new Set<string>();
  let current = factory.lines.find((line) => line.key === lineKey);
  while (current && !seen.has(current.key)) {
    seen.add(current.key);
    if (current.destination.kind === "ends_at") {
      return current.key;
    }
    const fed = current.destination.line;
    current = factory.lines.find((line) => line.key === fed);
  }
  return null;
}

/** How many more items each exit (by line and label) and each line's released chest counts in `next` than in `previous`. */
function increases(previous: FloorSnapshot, next: FloorSnapshot): Map<string, number> {
  const budget = new Map<string, number>();
  for (const line of next.line_floors) {
    const before = previous.line_floors.find((candidate) => candidate.key === line.key);
    for (const exit of line.exit_counts) {
      const was = before?.exit_counts.find((candidate) => candidate.label === exit.label)?.work_item_count ?? 0;
      budget.set(exitKey(line.key, exit.label), Math.max(0, exit.work_item_count - was));
    }
    budget.set(releasedKey(line.key), Math.max(0, (line.released_work_item_count ?? 0) - (before?.released_work_item_count ?? 0)));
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
export function snapshotDiff(factory: Factory, previous: FloorSnapshot, next: FloorSnapshot): SnapshotDiff {
  const before = places(previous);
  const after = places(next);
  const storedBefore = storedIn(previous);
  const moves: ItemMove[] = [];
  const vanished: number[] = [];

  for (const [workItemId, place] of after) {
    const was = before.get(workItemId);
    const to: Arrival = { kind: "station", lineKey: place.lineKey, stepLabel: place.stepLabel };
    const storage = storedBefore.get(workItemId);
    if (!was && storage !== undefined) {
      moves.push({ workItemId, from: { kind: "storage", lineKey: storage }, to });
    } else if (!was) {
      moves.push({ workItemId, from: { kind: "line_start", lineKey: place.lineKey }, to });
    } else if (was.lineKey !== place.lineKey || was.stepLabel !== place.stepLabel) {
      moves.push({ workItemId, from: { kind: "station", ...was }, to });
    }
  }

  const budget = increases(previous, next);
  const left = [...before].filter(([workItemId]) => !after.has(workItemId)).reverse();
  for (const [workItemId, was] of left) {
    const from: Departure = { kind: "station", ...was };
    const line = factory.lines.find((candidate) => candidate.key === was.lineKey);
    const exit = line?.exits.find((candidate) => take(budget, exitKey(was.lineKey, candidate.label)));
    if (exit) {
      moves.push({ workItemId, from, to: { kind: "exit", lineKey: was.lineKey, exitLabel: exit.label } });
      continue;
    }
    const ending = endingLineOf(factory, was.lineKey);
    if (ending && take(budget, releasedKey(ending))) {
      moves.push({ workItemId, from, to: { kind: "released", lineKey: ending } });
    } else {
      vanished.push(workItemId);
    }
  }
  return { moves, vanished };
}
