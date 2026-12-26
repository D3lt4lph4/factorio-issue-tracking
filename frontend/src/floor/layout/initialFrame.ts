// The parts of the floor the view frames. It opens on the first factory of the floor, in the order of the zones; on a narrow (phone)
// screen where that factory would not be legible whole, on its full height around its most troubled station.
import { StationState } from "../../api/servedList/StationState";
import type { FactoryLayout } from "./factory/factoryLayout";
import type { FloorLayout } from "./floorLayout";
import type { Rect, Size } from "./geometry";
import type { StationLayout } from "./line/lineLayout";

/** A view narrower than this many CSS pixels opens fitted to the height of the first factory when that factory would be too small whole. */
export const NARROW_VIEW_WIDTH: number = 760;
/** Fitting the whole factory must leave at least this many screen pixels per tile, or a narrow view fits the height instead. */
const LEGIBLE_PIXELS_PER_TILE: number = 16;
/** Tiles kept around a framed factory for its wall, and around the whole floor. */
const WALL_MARGIN: number = 2;

/** The first bottleneck of a factory, else its first blocked station, else its middle; x in tiles. */
function focusX(floorLayout: FloorLayout, { lineKeys, rect }: FactoryLayout): number {
  const stationLayouts: StationLayout[] = floorLayout.stations.filter(({ lineKey }: StationLayout): boolean => lineKeys.includes(lineKey));
  const troubledStationLayout: StationLayout | undefined =
    stationLayouts.find(({ stationFloor }: StationLayout): boolean => stationFloor.station_state === StationState.Bottleneck) ?? stationLayouts.find(({ stationFloor }: StationLayout): boolean => stationFloor.station_state === StationState.Blocked);
  return troubledStationLayout ? troubledStationLayout.rect.x + troubledStationLayout.rect.w / 2 : rect.x + rect.w / 2;
}

/** The part of the floor that shows one factory whole, its wall included; null when the floor has no such factory. In tiles. */
export function factoryFrame(floorLayout: FloorLayout, factoryKey: string): Rect | null {
  const rect: Rect | undefined = floorLayout.factories.find((factoryLayout: FactoryLayout): boolean => factoryLayout.factoryKey === factoryKey)?.rect;
  return rect ? { x: rect.x - WALL_MARGIN, y: rect.y - WALL_MARGIN, w: rect.w + 2 * WALL_MARGIN, h: rect.h + 2 * WALL_MARGIN } : null;
}

/** All the ground of the floor, the tracks around the factories included. In tiles. */
export function wholeFrame(floorLayout: FloorLayout): Rect {
  const { x, y, w, h }: Rect = floorLayout.bounds;
  return { x: x - WALL_MARGIN, y: y - WALL_MARGIN, w: w + 2 * WALL_MARGIN, h: h + 2 * WALL_MARGIN };
}

/** In tiles; `viewSize` in CSS pixels. */
export function initialFrame(floorLayout: FloorLayout, viewSize: Size): Rect {
  const { width: viewWidth, height: viewHeight }: Size = viewSize;
  const firstFactoryLayout: FactoryLayout = floorLayout.factories[0]!;
  const { rect }: FactoryLayout = firstFactoryLayout;
  if (viewWidth < NARROW_VIEW_WIDTH && viewHeight > 0 && Math.min(viewWidth / rect.w, viewHeight / rect.h) < LEGIBLE_PIXELS_PER_TILE) {
    const frameWidth: number = Math.min(rect.w, (rect.h * viewWidth) / viewHeight);
    const frameLeftX: number = Math.min(rect.x + rect.w - frameWidth, Math.max(rect.x, focusX(floorLayout, firstFactoryLayout) - frameWidth / 2));
    return { x: frameLeftX, y: rect.y, w: frameWidth, h: rect.h };
  }
  // The only factory of a floor is framed without its wall: the scene shows the ground around it as well.
  return floorLayout.factories.length > 1 ? factoryFrame(floorLayout, firstFactoryLayout.factoryKey)! : rect;
}
