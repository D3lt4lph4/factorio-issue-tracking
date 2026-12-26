// The size of a station's machine and where its places sit inside it: two rows of places when it has more than one.
import { MACHINE_HEADER_HEIGHT, MACHINE_HEIGHT, MACHINE_MIN_WIDTH, MACHINE_SIDE_ROOM, PLACE_ROW_COUNT, SLOT_PITCH } from "../floorMeasures";
import type { Point, Rect } from "../geometry";

/** The rows and columns the places of a machine stand in. */
interface PlaceGrid {
  rowCount: number;
  columnCount: number;
}

function placeGrid(placeCount: number): PlaceGrid {
  const rowCount: number = placeCount === 1 ? 1 : PLACE_ROW_COUNT;
  return { rowCount, columnCount: Math.ceil(placeCount / rowCount) };
}

/** In whole tiles. */
export function machineWidth(placeCount: number): number {
  const { columnCount }: PlaceGrid = placeGrid(placeCount);
  return Math.max(MACHINE_MIN_WIDTH, Math.ceil(columnCount * SLOT_PITCH + MACHINE_SIDE_ROOM));
}

/** Centres of the places of a machine, column after column, each column from top to bottom. */
export function stationPlaces(placeCount: number, machineRect: Rect): Point[] {
  const { rowCount, columnCount }: PlaceGrid = placeGrid(placeCount);
  const placesCentreX: number = machineRect.x + machineRect.w / 2;
  const placesCentreY: number = machineRect.y + MACHINE_HEADER_HEIGHT + (MACHINE_HEIGHT - MACHINE_HEADER_HEIGHT) / 2;
  return Array.from({ length: placeCount }, (_: undefined, index: number): Point => {
    const column: number = Math.floor(index / rowCount);
    const row: number = index % rowCount;
    return {
      x: placesCentreX + (column - (columnCount - 1) / 2) * SLOT_PITCH,
      y: placesCentreY + (row - (rowCount - 1) / 2) * SLOT_PITCH,
    };
  });
}
