// What a tap on the floor touches: a work item (and so its station), a station, the belt leading into a station, a storage tank, a rocket silo,
// the items spilled beside a line, its parked tank, or an ore patch.
import { FloorHitKind } from "./FloorHitKind";
import { WORK_ITEM_SIZE } from "./floorMeasures";
import type { FloorLayout } from "./floorLayout";
import { contains, type Point, type Rect } from "./geometry";
import type { ParkedTankLayout, SiloLayout, SpillLayout, StationLayout, StorageLayout } from "./line/lineLayout";
import type { OreLayout } from "./oreLayout";

export type FloorHit =
  | {
      kind: typeof FloorHitKind.Station;
      lineKey: string;
      stepLabel: string;
      /** Set when the tap touched a work item. */
      workItemId: number | null;
    }
  | { kind: typeof FloorHitKind.Storage; lineKey: string }
  | { kind: typeof FloorHitKind.Silo; lineKey: string }
  | { kind: typeof FloorHitKind.Spill; lineKey: string }
  | { kind: typeof FloorHitKind.Parked; lineKey: string; label: string }
  | { kind: typeof FloorHitKind.Ore; name: string };

/** What tells two hits apart as targets: a tap on another item of the same station is the same target. */
export function targetKey(floorHit: FloorHit): string {
  switch (floorHit.kind) {
    case FloorHitKind.Station:
      return `${floorHit.kind}|${floorHit.lineKey}|${floorHit.stepLabel}`;
    case FloorHitKind.Ore:
      return `${floorHit.kind}|${floorHit.name}`;
    case FloorHitKind.Parked:
      return `${floorHit.kind}|${floorHit.lineKey}|${floorHit.label}`;
    default:
      return `${floorHit.kind}|${floorHit.lineKey}`;
  }
}

/** Room above a machine or tank taken by its name, which also selects it. */
const NAME_HEIGHT_ABOVE: number = 1;

/** Finds what a point touches among the things of one kind; `tolerance` (in tiles) widens each of them. */
type KindHitTest = (floorLayout: FloorLayout, point: Point, tolerance: number) => FloorHit | null;

/** The rect of a thing together with the name written above it. */
function withNameAbove({ x, y, w, h }: Rect): Rect {
  return { x, y: y - NAME_HEIGHT_ABOVE, w, h: h + NAME_HEIGHT_ABOVE };
}

/** The work item nearest to the point, among those within reach. */
function workItemHit(floorLayout: FloorLayout, point: Point, tolerance: number): FloorHit | null {
  const reachFromCentre: number = WORK_ITEM_SIZE / 2 + tolerance;
  let nearest: { floorHit: FloorHit; distance: number } | null = null;
  for (const workItemLayout of floorLayout.workItems) {
    const distanceX: number = Math.abs(point.x - workItemLayout.centre.x);
    const distanceY: number = Math.abs(point.y - workItemLayout.centre.y);
    if (distanceX <= reachFromCentre && distanceY <= reachFromCentre) {
      const distance: number = Math.hypot(distanceX, distanceY);
      if (!nearest || distance < nearest.distance) {
        nearest = {
          floorHit: { kind: FloorHitKind.Station, lineKey: workItemLayout.lineKey, stepLabel: workItemLayout.stepLabel, workItemId: workItemLayout.workItem.work_item_id },
          distance,
        };
      }
    }
  }
  return nearest?.floorHit ?? null;
}

function storageHit(floorLayout: FloorLayout, point: Point, tolerance: number): FloorHit | null {
  const storageLayout: StorageLayout | undefined = floorLayout.storages.find(({ rect }: StorageLayout): boolean => contains(withNameAbove(rect), point, tolerance));
  return storageLayout ? { kind: FloorHitKind.Storage, lineKey: storageLayout.lineKey } : null;
}

function spillHit(floorLayout: FloorLayout, point: Point, tolerance: number): FloorHit | null {
  const spillLayout: SpillLayout | undefined = floorLayout.spills.find(({ rect }: SpillLayout): boolean => contains(rect, point, tolerance));
  return spillLayout ? { kind: FloorHitKind.Spill, lineKey: spillLayout.lineKey } : null;
}

function parkedTankHit(floorLayout: FloorLayout, point: Point, tolerance: number): FloorHit | null {
  const parkedTankLayout: ParkedTankLayout | undefined = floorLayout.parkedTanks.find(({ rect }: ParkedTankLayout): boolean => contains(rect, point, tolerance));
  return parkedTankLayout ? { kind: FloorHitKind.Parked, lineKey: parkedTankLayout.lineKey, label: parkedTankLayout.label } : null;
}

function oreHit(floorLayout: FloorLayout, point: Point, tolerance: number): FloorHit | null {
  const oreLayout: OreLayout | undefined = floorLayout.ores.find(({ rect }: OreLayout): boolean => contains(withNameAbove(rect), point, tolerance));
  return oreLayout ? { kind: FloorHitKind.Ore, name: oreLayout.patch.name } : null;
}

function siloHit(floorLayout: FloorLayout, point: Point, tolerance: number): FloorHit | null {
  const siloLayout: SiloLayout | undefined = floorLayout.silos.find(({ rect }: SiloLayout): boolean => contains(rect, point, tolerance));
  return siloLayout ? { kind: FloorHitKind.Silo, lineKey: siloLayout.lineKey } : null;
}

function stationHit(floorLayout: FloorLayout, point: Point, tolerance: number): FloorHit | null {
  const stationLayout: StationLayout | undefined = floorLayout.stations.find(({ rect }: StationLayout): boolean => contains(withNameAbove(rect), point, tolerance));
  return stationLayout ? { kind: FloorHitKind.Station, lineKey: stationLayout.lineKey, stepLabel: stationLayout.step.label, workItemId: null } : null;
}

/** The belt leading into a station counts as the station. */
function beltHit(floorLayout: FloorLayout, point: Point, tolerance: number): FloorHit | null {
  for (const belt of floorLayout.belts) {
    if (belt.stepLabel !== null && contains(belt.rect, point, tolerance)) {
      return { kind: FloorHitKind.Station, lineKey: belt.lineKey, stepLabel: belt.stepLabel, workItemId: null };
    }
  }
  return null;
}

/** Where two things are both touched, the kind that comes first here wins. */
const HIT_TESTS_WITHOUT_WORK_ITEMS: readonly KindHitTest[] = [storageHit, spillHit, parkedTankHit, oreHit, siloHit, stationHit, beltHit];
const HIT_TESTS_WITH_WORK_ITEMS: readonly KindHitTest[] = [workItemHit, ...HIT_TESTS_WITHOUT_WORK_ITEMS];

/**
 * `tolerance` (in tiles) widens every target, so small things stay tappable when the floor is zoomed out.
 * Without `withWorkItems` (the simplified floor, where items are not drawn) work items are not found.
 */
export function hitTest(floorLayout: FloorLayout, point: Point, { tolerance = 0, withWorkItems = true }: { tolerance?: number; withWorkItems?: boolean } = {}): FloorHit | null {
  for (const kindHitTest of withWorkItems ? HIT_TESTS_WITH_WORK_ITEMS : HIT_TESTS_WITHOUT_WORK_ITEMS) {
    const floorHit: FloorHit | null = kindHitTest(floorLayout, point, tolerance);
    if (floorHit) {
      return floorHit;
    }
  }
  return null;
}
