// The size of a station's machine and where its places sit inside it: two rows of places when it has more than one.
import { MACHINE_HEADER, MACHINE_HEIGHT, MACHINE_MIN_WIDTH, SLOT_PITCH } from "./floorMeasures";
import type { Point } from "./geometry";

function grid(places: number): { rows: number; columns: number } {
  const rows = places <= 1 ? 1 : 2;
  return { rows, columns: Math.ceil(Math.max(1, places) / rows) };
}

/** In whole tiles. */
export function machineWidth(places: number): number {
  const { columns } = grid(places);
  return Math.max(MACHINE_MIN_WIDTH, Math.ceil(columns * SLOT_PITCH + 1));
}

/** Centres of the places, column after column, for a machine whose left edge is `left` and whose centre line is `centreY`. */
export function stationSlots(places: number, left: number, centreY: number): Point[] {
  const { rows, columns } = grid(places);
  const centreX = left + machineWidth(places) / 2;
  const top = centreY - MACHINE_HEIGHT / 2;
  const slotsCentreY = top + MACHINE_HEADER + (MACHINE_HEIGHT - MACHINE_HEADER) / 2;
  const slots: Point[] = [];
  for (let index = 0; index < Math.max(1, places); index += 1) {
    const column = Math.floor(index / rows);
    const row = index % rows;
    slots.push({
      x: centreX + (column - (columns - 1) / 2) * SLOT_PITCH,
      y: slotsCentreY + (row - (rows - 1) / 2) * SLOT_PITCH,
    });
  }
  return slots;
}
