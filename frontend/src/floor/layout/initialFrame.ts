// The part of the floor the view opens on: the whole floor where it fits legibly, otherwise (a narrow phone screen) the floor's full height around its most troubled station.
import type { FactoryLayout, FloorLayout } from "./floorLayout";
import type { Rect } from "./geometry";

/** A view narrower than this many CSS pixels opens fitted to the floor's height when the whole floor would be too small. */
export const NARROW_VIEW = 760;
/** Fitting the whole floor must leave at least this many screen pixels per tile, or a narrow view fits the height instead. */
const LEGIBLE_TILE = 16;
/** Tiles kept around a framed factory for its wall. */
const WALL_ROOM = 2;

/** The first bottleneck, else the first blocked station, else the middle of the floor; x in tiles. */
function focusX(layout: FloorLayout): number {
  const troubled =
    layout.stations.find((station) => station.station.state === "bottleneck") ??
    layout.stations.find((station) => station.station.state === "blocked");
  return troubled ? troubled.rect.x + troubled.rect.w / 2 : layout.width / 2;
}

/** The part of the floor that shows one factory whole, its wall included; null when the floor has no such factory. In tiles. */
export function factoryFrame(layout: FloorLayout, kind: FactoryLayout["kind"]): Rect | null {
  const rect = layout.factories.find((factory) => factory.kind === kind)?.rect;
  return rect ? { x: rect.x - WALL_ROOM, y: rect.y - WALL_ROOM, w: rect.w + 2 * WALL_ROOM, h: rect.h + 2 * WALL_ROOM } : null;
}

/** In tiles; `viewWidth`, `viewHeight` in CSS pixels. */
export function initialFrame(layout: FloorLayout, viewWidth: number, viewHeight: number): Rect {
  const whole = { x: 0, y: 0, w: layout.width, h: layout.height };
  const fitAllTile = Math.min(viewWidth / layout.width, viewHeight / layout.height);
  if (viewWidth >= NARROW_VIEW || fitAllTile >= LEGIBLE_TILE || viewHeight <= 0) {
    return whole;
  }
  const w = Math.min(layout.width, (layout.height * viewWidth) / viewHeight);
  const x = Math.min(layout.width - w, Math.max(0, focusX(layout) - w / 2));
  return { x, y: 0, w, h: layout.height };
}
