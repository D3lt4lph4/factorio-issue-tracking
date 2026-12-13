// The way an item travels along the belts of a floor layout: out of a storage tank or a station, along its line's row, through the corner and merger
// into the line it feeds, to a spot, a station or a chest.
// Pure TypeScript on the layout; null when no forward way along the belts exists (the item then simply appears).
import type { FloorLayout, RowLayout } from "../layout/floorLayout";
import type { Point } from "../layout/geometry";
import type { Departure } from "./snapshotDiff";

/** A spot of the new layout (on a belt or in a station's place), or a chest. */
export type TravelTarget =
  | { kind: "spot"; lineKey: string; stepLabel: string; on: "belt" | "station"; centre: Point }
  | { kind: "released"; lineKey: string }
  | { kind: "exit"; lineKey: string; exitLabel: string };

const EPSILON = 1e-6;

function push(path: Point[], point: Point): void {
  const last = path[path.length - 1];
  if (!last || Math.abs(last.x - point.x) > EPSILON || Math.abs(last.y - point.y) > EPSILON) {
    path.push(point);
  }
}

interface Approach {
  lineKey: string;
  /** Where on the row the item leaves the belt's centre line. */
  x: number;
  /** The points after leaving the centre line. */
  finish: Point[];
}

function approachOf(layout: FloorLayout, target: TravelTarget): Approach | null {
  switch (target.kind) {
    case "spot": {
      if (target.on === "belt") {
        return { lineKey: target.lineKey, x: target.centre.x, finish: [target.centre] };
      }
      const station = layout.stations.find(
        (candidate) => candidate.lineKey === target.lineKey && candidate.step.label === target.stepLabel,
      );
      return station ? { lineKey: target.lineKey, x: station.rect.x, finish: [target.centre] } : null;
    }
    case "released": {
      const chest = layout.chests.find((candidate) => candidate.kind === "released" && candidate.lineKey === target.lineKey);
      return chest
        ? { lineKey: target.lineKey, x: chest.rect.x, finish: [{ x: chest.rect.x + chest.rect.w / 2, y: chest.rect.y + chest.rect.h / 2 }] }
        : null;
    }
    case "exit": {
      const line = layout.chests.filter((candidate) => candidate.kind === "exit" && candidate.lineKey === target.lineKey);
      const chest = line.find((candidate) => candidate.exitLabel === target.exitLabel);
      if (!chest) {
        return null;
      }
      const centre = { x: chest.rect.x + chest.rect.w / 2, y: chest.rect.y + chest.rect.h / 2 };
      return { lineKey: target.lineKey, x: centre.x, finish: [centre] };
    }
  }
}

/** Points in tiles, from where the item leaves its departure to its target. */
export function travelPath(layout: FloorLayout, from: Departure, target: TravelTarget): Point[] | null {
  const rows = new Map<string, RowLayout>(layout.rows.map((row) => [row.lineKey, row]));
  const approach = approachOf(layout, target);
  const startRow = rows.get(from.lineKey);
  if (!approach || !startRow) {
    return null;
  }

  const path: Point[] = [];
  let x: number;
  if (from.kind === "station") {
    const station = layout.stations.find(
      (candidate) => candidate.lineKey === from.lineKey && candidate.step.label === from.stepLabel,
    );
    if (!station) {
      return null;
    }
    x = station.rect.x + station.rect.w;
    push(path, { x: station.rect.x + station.rect.w / 2, y: startRow.y });
  } else if (from.kind === "storage") {
    const tank = layout.storages.find((candidate) => candidate.lineKey === from.lineKey);
    if (!tank) {
      return null;
    }
    x = tank.rect.x + tank.rect.w;
    push(path, { x: tank.rect.x + tank.rect.w / 2, y: startRow.y });
  } else {
    x = startRow.startX;
  }
  push(path, { x, y: startRow.y });

  let row = startRow;
  const seen = new Set<string>([row.lineKey]);
  while (row.lineKey !== approach.lineKey) {
    const fed = row.feeds === null ? undefined : rows.get(row.feeds);
    const merger = layout.mergers.find((candidate) => candidate.intoLineKey === row.feeds);
    if (!fed || !merger || seen.has(fed.lineKey)) {
      return null;
    }
    seen.add(fed.lineKey);
    const mergerX = merger.rect.x + merger.rect.w / 2;
    push(path, { x: mergerX, y: row.y });
    push(path, { x: mergerX, y: fed.y });
    x = mergerX;
    row = fed;
  }
  if (approach.x < x - EPSILON) {
    return null;
  }
  push(path, { x: approach.x, y: row.y });
  for (const point of approach.finish) {
    push(path, point);
  }
  return path;
}
