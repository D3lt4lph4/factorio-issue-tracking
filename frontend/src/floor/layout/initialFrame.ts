// The parts of the floor the view frames. It opens on the main factory when the floor has several, on the whole floor of a single one where it
// fits legibly, and on a narrow (phone) screen where it does not on the floor's full height around its most troubled station.
import { MAIN_FACTORY_KEY } from "./factoryFormation";
import type { FloorLayout } from "./floorLayout";
import type { Rect, Size } from "./geometry";

/** A view narrower than this many CSS pixels opens fitted to the floor's height when the whole floor would be too small. */
export const NARROW_VIEW_WIDTH = 760;
/** Fitting the whole floor must leave at least this many screen pixels per tile, or a narrow view fits the height instead. */
const LEGIBLE_PIXELS_PER_TILE = 16;
/** Tiles kept around a framed factory for its wall, and around the whole floor. */
const WALL_MARGIN = 2;

/** The first bottleneck, else the first blocked station, else the middle of the floor; x in tiles. */
function focusX(floorLayout: FloorLayout): number {
  const troubledStationLayout =
    floorLayout.stations.find((station) => station.station.station_state === "bottleneck") ??
    floorLayout.stations.find((station) => station.station.station_state === "blocked");
  return troubledStationLayout ? troubledStationLayout.rect.x + troubledStationLayout.rect.w / 2 : floorLayout.width / 2;
}

/** The part of the floor that shows one factory whole, its wall included; null when the floor has no such factory. In tiles. */
export function factoryFrame(floorLayout: FloorLayout, factoryKey: string): Rect | null {
  const rect = floorLayout.factories.find((factoryLayout) => factoryLayout.factoryKey === factoryKey)?.rect;
  return rect ? { x: rect.x - WALL_MARGIN, y: rect.y - WALL_MARGIN, w: rect.w + 2 * WALL_MARGIN, h: rect.h + 2 * WALL_MARGIN } : null;
}

/** All the ground of the floor, the tracks around the factories included. In tiles. */
export function wholeFrame(floorLayout: FloorLayout): Rect {
  const { x, y, w, h } = floorLayout.bounds;
  return { x: x - WALL_MARGIN, y: y - WALL_MARGIN, w: w + 2 * WALL_MARGIN, h: h + 2 * WALL_MARGIN };
}

/** In tiles; `viewSize` in CSS pixels. */
export function initialFrame(floorLayout: FloorLayout, viewSize: Size): Rect {
  const { width: viewWidth, height: viewHeight } = viewSize;
  if (floorLayout.factories.length > 1 && viewWidth >= NARROW_VIEW_WIDTH) {
    return (factoryFrame(floorLayout, MAIN_FACTORY_KEY) ?? factoryFrame(floorLayout, floorLayout.factories[0]!.factoryKey))!;
  }
  const wholeFloor = { x: 0, y: 0, w: floorLayout.width, h: floorLayout.height };
  const pixelsPerTileFittingAll = Math.min(viewWidth / floorLayout.width, viewHeight / floorLayout.height);
  if (viewWidth >= NARROW_VIEW_WIDTH || pixelsPerTileFittingAll >= LEGIBLE_PIXELS_PER_TILE || viewHeight <= 0) {
    return wholeFloor;
  }
  const frameWidth = Math.min(floorLayout.width, (floorLayout.height * viewWidth) / viewHeight);
  const frameLeftX = Math.min(floorLayout.width - frameWidth, Math.max(0, focusX(floorLayout) - frameWidth / 2));
  return { x: frameLeftX, y: 0, w: frameWidth, h: floorLayout.height };
}
