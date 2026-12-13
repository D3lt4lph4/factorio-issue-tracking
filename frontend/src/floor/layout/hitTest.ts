// What a tap on the floor touches: a work item (and so its station), a station, or the belt leading into a station.
import { ITEM_SIZE } from "./floorMeasures";
import type { FloorLayout } from "./floorLayout";
import { contains, type Point } from "./geometry";

export interface FloorHit {
  lineKey: string;
  stepLabel: string;
  /** Set when the tap touched a work item. */
  workItemId: number | null;
}

/** Room above a machine taken by its step name, which also selects it. */
const NAME_ABOVE = 1;

/**
 * `tolerance` (in tiles) widens every target, so small things stay tappable when the floor is zoomed out.
 * Without `withItems` (the simplified floor, where items are not drawn) only stations and belts are found.
 */
export function hitTest(layout: FloorLayout, point: Point, tolerance = 0, withItems = true): FloorHit | null {
  const reach = ITEM_SIZE / 2 + tolerance;
  let nearest: { hit: FloorHit; distance: number } | null = null;
  for (const item of withItems ? layout.items : []) {
    const dx = Math.abs(point.x - item.centre.x);
    const dy = Math.abs(point.y - item.centre.y);
    if (dx <= reach && dy <= reach) {
      const distance = Math.hypot(dx, dy);
      if (!nearest || distance < nearest.distance) {
        nearest = {
          hit: { lineKey: item.lineKey, stepLabel: item.stepLabel, workItemId: item.item.work_item_id },
          distance,
        };
      }
    }
  }
  if (nearest) {
    return nearest.hit;
  }

  for (const station of layout.stations) {
    const { x, y, w, h } = station.rect;
    if (contains({ x, y: y - NAME_ABOVE, w, h: h + NAME_ABOVE }, point, tolerance)) {
      return { lineKey: station.lineKey, stepLabel: station.step.label, workItemId: null };
    }
  }

  for (const belt of layout.belts) {
    if (belt.stepLabel !== null && contains(belt.rect, point, tolerance)) {
      return { lineKey: belt.lineKey, stepLabel: belt.stepLabel, workItemId: null };
    }
  }
  return null;
}
