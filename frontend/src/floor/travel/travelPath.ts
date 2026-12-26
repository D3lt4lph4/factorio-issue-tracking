// The way an item travels along the belts of a floor layout: out of a storage tank or a station, along its line's row, through the corner and merger
// into the line it feeds, to a spot, a station or a chest.
// Pure TypeScript on the layout; null when no forward way along the belts exists (the item then simply appears).
import type { MergerLayout } from "../layout/feederLayout";
import type { FloorLayout } from "../layout/floorLayout";
import type { ChestLayout, RowLayout, SiloLayout, StationLayout, StorageLayout } from "../layout/line/lineLayout";
import type { Point } from "../layout/geometry";
import { LinePart } from "../layout/line/LinePart";
import { DepartureKind } from "./DepartureKind";
import type { Departure } from "./snapshotDiff";
import { TravelTargetKind } from "./TravelTargetKind";

/** A spot of the new layout (on a belt or in a station's place), or a chest. */
export type TravelTarget =
  | { kind: typeof TravelTargetKind.Spot; lineKey: string; stepLabel: string; on: LinePart; centrePoint: Point }
  | { kind: typeof TravelTargetKind.Released; lineKey: string }
  | { kind: typeof TravelTargetKind.Exit; lineKey: string; exitLabel: string };

/** Two points no farther apart than this, in tiles, are one place. */
export const SAME_PLACE_DISTANCE: number = 1e-6;

function push(pathPoints: Point[], point: Point): void {
  const lastPoint: Point | undefined = pathPoints[pathPoints.length - 1];
  if (!lastPoint || Math.abs(lastPoint.x - point.x) > SAME_PLACE_DISTANCE || Math.abs(lastPoint.y - point.y) > SAME_PLACE_DISTANCE) {
    pathPoints.push(point);
  }
}

interface Approach {
  lineKey: string;
  /** Where on the row the item leaves the belt's centre line. */
  x: number;
  /** The points after leaving the centre line. */
  finishPoints: Point[];
}

function approachOf(floorLayout: FloorLayout, travelTarget: TravelTarget): Approach | null {
  switch (travelTarget.kind) {
    case TravelTargetKind.Spot: {
      if (travelTarget.on === LinePart.Belt) {
        return { lineKey: travelTarget.lineKey, x: travelTarget.centrePoint.x, finishPoints: [travelTarget.centrePoint] };
      }
      const stationLayout: StationLayout | undefined = floorLayout.stations.find(
        (candidate: StationLayout): boolean => candidate.lineKey === travelTarget.lineKey && candidate.step.label === travelTarget.stepLabel,
      );
      return stationLayout ? { lineKey: travelTarget.lineKey, x: stationLayout.rect.x, finishPoints: [travelTarget.centrePoint] } : null;
    }
    case TravelTargetKind.Released: {
      const siloLayout: SiloLayout | undefined = floorLayout.silos.find((candidate: SiloLayout): boolean => candidate.lineKey === travelTarget.lineKey);
      return siloLayout
        ? { lineKey: travelTarget.lineKey, x: siloLayout.rect.x, finishPoints: [{ x: siloLayout.rect.x + siloLayout.rect.w / 2, y: siloLayout.rect.y + siloLayout.rect.h / 2 }] }
        : null;
    }
    case TravelTargetKind.Exit: {
      const chestLayoutsOfLine: ChestLayout[] = floorLayout.chests.filter((candidate: ChestLayout): boolean => candidate.lineKey === travelTarget.lineKey);
      const chestLayout: ChestLayout | undefined = chestLayoutsOfLine.find((candidate: ChestLayout): boolean => candidate.exitLabel === travelTarget.exitLabel);
      if (!chestLayout) {
        return null;
      }
      const centre: Point = { x: chestLayout.rect.x + chestLayout.rect.w / 2, y: chestLayout.rect.y + chestLayout.rect.h / 2 };
      return { lineKey: travelTarget.lineKey, x: centre.x, finishPoints: [centre] };
    }
  }
}

/** Points in tiles, from where the item leaves its departure to its target. */
export function travelPath(floorLayout: FloorLayout, departure: Departure, travelTarget: TravelTarget): Point[] | null {
  const rowLayouts: Map<string, RowLayout> = new Map(floorLayout.rows.map((row: RowLayout): [string, RowLayout] => [row.lineKey, row]));
  const approach: Approach | null = approachOf(floorLayout, travelTarget);
  const startRowLayout: RowLayout | undefined = rowLayouts.get(departure.lineKey);
  if (!approach || !startRowLayout) {
    return null;
  }

  const pathPoints: Point[] = [];
  let x: number;
  if (departure.kind === DepartureKind.Station) {
    const stationLayout: StationLayout | undefined = floorLayout.stations.find(
      (candidate: StationLayout): boolean => candidate.lineKey === departure.lineKey && candidate.step.label === departure.stepLabel,
    );
    if (!stationLayout) {
      return null;
    }
    x = stationLayout.rect.x + stationLayout.rect.w;
    push(pathPoints, { x: stationLayout.rect.x + stationLayout.rect.w / 2, y: startRowLayout.y });
  } else if (departure.kind === DepartureKind.Storage) {
    const storageLayout: StorageLayout | undefined = floorLayout.storages.find((candidate: StorageLayout): boolean => candidate.lineKey === departure.lineKey);
    if (!storageLayout) {
      return null;
    }
    x = storageLayout.rect.x + storageLayout.rect.w;
    push(pathPoints, { x: storageLayout.rect.x + storageLayout.rect.w / 2, y: startRowLayout.y });
  } else {
    x = startRowLayout.startX;
  }
  push(pathPoints, { x, y: startRowLayout.y });

  let rowLayout: RowLayout = startRowLayout;
  const passedLineKeys: Set<string> = new Set([rowLayout.lineKey]);
  while (rowLayout.lineKey !== approach.lineKey) {
    const fedRowLayout: RowLayout | undefined = rowLayout.feeds === null ? undefined : rowLayouts.get(rowLayout.feeds);
    const mergerLayout: MergerLayout | undefined = floorLayout.mergers.find((candidate: MergerLayout): boolean => candidate.intoLineKey === rowLayout.feeds);
    if (!fedRowLayout || !mergerLayout || passedLineKeys.has(fedRowLayout.lineKey)) {
      return null;
    }
    passedLineKeys.add(fedRowLayout.lineKey);
    const mergerX: number = mergerLayout.rect.x + mergerLayout.rect.w / 2;
    push(pathPoints, { x: mergerX, y: rowLayout.y });
    push(pathPoints, { x: mergerX, y: fedRowLayout.y });
    x = mergerX;
    rowLayout = fedRowLayout;
  }
  if (approach.x < x - SAME_PLACE_DISTANCE) {
    return null;
  }
  push(pathPoints, { x: approach.x, y: rowLayout.y });
  for (const point of approach.finishPoints) {
    push(pathPoints, point);
  }
  return pathPoints;
}
