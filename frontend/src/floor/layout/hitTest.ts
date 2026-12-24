// What a tap on the floor touches: a work item (and so its station), a station, the belt leading into a station, a storage tank, a rocket silo,
// the items spilled beside a line, its parked tank, or an ore patch.
import { ITEM_SIZE } from "./floorMeasures";
import type { FloorLayout } from "./floorLayout";
import { contains, type Point } from "./geometry";

export type FloorHit =
  | {
      kind: "station";
      lineKey: string;
      stepLabel: string;
      /** Set when the tap touched a work item. */
      workItemId: number | null;
    }
  | { kind: "storage"; lineKey: string }
  | { kind: "silo"; lineKey: string }
  | { kind: "spill"; lineKey: string }
  | { kind: "parked"; lineKey: string; label: string }
  | { kind: "ore"; name: string };

/** What tells two hits apart as targets: a tap on another item of the same station is the same target. */
export function targetKey(hit: FloorHit): string {
  switch (hit.kind) {
    case "station":
      return `station|${hit.lineKey}|${hit.stepLabel}`;
    case "ore":
      return `ore|${hit.name}`;
    case "parked":
      return `parked|${hit.lineKey}|${hit.label}`;
    default:
      return `${hit.kind}|${hit.lineKey}`;
  }
}

/** Room above a machine or tank taken by its name, which also selects it. */
const NAME_ABOVE = 1;

/**
 * `tolerance` (in tiles) widens every target, so small things stay tappable when the floor is zoomed out.
 * Without `withItems` (the simplified floor, where items are not drawn) work items are not found.
 */
export function hitTest(floorLayout: FloorLayout, point: Point, tolerance = 0, withItems = true): FloorHit | null {
  const reachFromCentre = ITEM_SIZE / 2 + tolerance;
  let nearest: { hit: FloorHit; distance: number } | null = null;
  for (const item of withItems ? floorLayout.items : []) {
    const distanceX = Math.abs(point.x - item.centre.x);
    const distanceY = Math.abs(point.y - item.centre.y);
    if (distanceX <= reachFromCentre && distanceY <= reachFromCentre) {
      const distance = Math.hypot(distanceX, distanceY);
      if (!nearest || distance < nearest.distance) {
        nearest = {
          hit: { kind: "station", lineKey: item.lineKey, stepLabel: item.stepLabel, workItemId: item.item.work_item_id },
          distance,
        };
      }
    }
  }
  if (nearest) {
    return nearest.hit;
  }

  for (const storage of floorLayout.storages) {
    const { x, y, w, h } = storage.rect;
    if (contains({ x, y: y - NAME_ABOVE, w, h: h + NAME_ABOVE }, point, tolerance)) {
      return { kind: "storage", lineKey: storage.lineKey };
    }
  }

  for (const spill of floorLayout.spills) {
    if (contains(spill.rect, point, tolerance)) {
      return { kind: "spill", lineKey: spill.lineKey };
    }
  }

  for (const tank of floorLayout.parkedTanks) {
    if (contains(tank.rect, point, tolerance)) {
      return { kind: "parked", lineKey: tank.lineKey, label: tank.label };
    }
  }

  for (const ore of floorLayout.ores) {
    const { x, y, w, h } = ore.rect;
    if (contains({ x, y: y - NAME_ABOVE, w, h: h + NAME_ABOVE }, point, tolerance)) {
      return { kind: "ore", name: ore.patch.name };
    }
  }

  for (const silo of floorLayout.silos) {
    if (contains(silo.rect, point, tolerance)) {
      return { kind: "silo", lineKey: silo.lineKey };
    }
  }

  for (const station of floorLayout.stations) {
    const { x, y, w, h } = station.rect;
    if (contains({ x, y: y - NAME_ABOVE, w, h: h + NAME_ABOVE }, point, tolerance)) {
      return { kind: "station", lineKey: station.lineKey, stepLabel: station.step.label, workItemId: null };
    }
  }

  for (const belt of floorLayout.belts) {
    if (belt.stepLabel !== null && contains(belt.rect, point, tolerance)) {
      return { kind: "station", lineKey: belt.lineKey, stepLabel: belt.stepLabel, workItemId: null };
    }
  }
  return null;
}
