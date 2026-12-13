// Where waiting items sit on the belt before a station: piled against the station entrance, two across, the oldest nearest the entrance.
import {
  BELT_MAX_LENGTH,
  BELT_MIN_LENGTH,
  ITEM_LANE_OFFSET,
  ITEM_PITCH,
  PILE_GAP,
} from "./floorMeasures";
import type { Point } from "./geometry";

/** A belt long enough for `waiting` items, between the minimum and maximum lengths, in whole tiles. */
export function beltLength(waiting: number): number {
  // Leave free belt behind the pile so a full belt does not look crammed.
  const needed = PILE_GAP + Math.ceil(waiting / 2) * ITEM_PITCH + 3 * PILE_GAP;
  return Math.min(BELT_MAX_LENGTH, Math.max(BELT_MIN_LENGTH, Math.ceil(needed)));
}

export interface BeltPile {
  /** One per shown item, in the order of the waiting items. */
  spots: Point[];
  /** Where the count of the items that do not fit is shown, and that count; null when all fit. */
  overflow: { at: Point; count: number } | null;
}

/**
 * `entranceX` is the left edge of the station, `beltY` the belt's centre line, `length` the belt's length.
 * When more items wait than fit, the farthest column shows the count of the rest instead.
 */
export function beltPile(waiting: number, entranceX: number, beltY: number, length: number): BeltPile {
  const columns = Math.max(1, Math.floor((length - 2 * PILE_GAP) / ITEM_PITCH));
  const fits = waiting <= columns * 2;
  const shown = fits ? waiting : (columns - 1) * 2;
  const columnX = (column: number) => entranceX - PILE_GAP - ITEM_PITCH * (column + 0.5);

  const spots: Point[] = [];
  for (let index = 0; index < shown; index += 1) {
    const column = Math.floor(index / 2);
    const aloneInColumn = index % 2 === 0 && index === shown - 1;
    const lane = aloneInColumn ? 0 : index % 2 === 0 ? -1 : 1;
    spots.push({ x: columnX(column), y: beltY + lane * ITEM_LANE_OFFSET });
  }
  const overflow = fits ? null : { at: { x: columnX(columns - 1), y: beltY }, count: waiting - shown };
  return { spots, overflow };
}
