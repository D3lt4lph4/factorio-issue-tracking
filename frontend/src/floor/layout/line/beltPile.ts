// Where waiting items sit on the belt before a station: piled against the station's entrance, two across, the oldest nearest the entrance.
import {
  BELT_MAX_LENGTH,
  BELT_MIN_LENGTH,
  FREE_BELT_LENGTH_BEHIND_PILE,
  ITEM_LANE_OFFSET,
  ITEM_PITCH,
  ITEM_COUNT_ACROSS_BELT,
  PILE_GAP,
} from "../floorMeasures";

/** A belt long enough for its waiting items, between the minimum and maximum lengths, in whole tiles. */
export function beltLength(waitingItemCount: number): number {
  const neededLength = PILE_GAP + Math.ceil(waitingItemCount / ITEM_COUNT_ACROSS_BELT) * ITEM_PITCH + FREE_BELT_LENGTH_BEHIND_PILE;
  return Math.min(BELT_MAX_LENGTH, Math.max(BELT_MIN_LENGTH, Math.ceil(neededLength)));
}

/** A point on the belt before a station, whichever way the belt runs. */
export interface BeltSpot {
  distanceBeforeStation: number;
  /** Negative above a belt running east or left of one running south or north, positive on the other side. */
  offsetFromCentreLine: number;
}

export interface BeltPile {
  /** One per shown item, in the order of the waiting items. */
  beltSpots: BeltSpot[];
  /** Where the count of the items that do not fit is shown, and that count; null when all fit. */
  overflow: { beltSpot: BeltSpot; count: number } | null;
}

/** When more items wait than fit on the belt, the ranks nearest the station hold items and the farthest shows the count of the rest. */
export function beltPile(waitingItemCount: number, lengthOfBelt: number): BeltPile {
  // A rank is the items side by side across the belt; the pile keeps its gap from both ends of the belt.
  const rankCount = Math.max(1, Math.floor((lengthOfBelt - 2 * PILE_GAP) / ITEM_PITCH));
  const distanceOfRank = (rank: number) => PILE_GAP + ITEM_PITCH * (rank + 0.5);
  if (waitingItemCount <= rankCount * ITEM_COUNT_ACROSS_BELT) {
    return { beltSpots: pileSpots(waitingItemCount, distanceOfRank), overflow: null };
  }
  const shownItemCount = (rankCount - 1) * ITEM_COUNT_ACROSS_BELT;
  return {
    beltSpots: pileSpots(shownItemCount, distanceOfRank),
    overflow: {
      beltSpot: { distanceBeforeStation: distanceOfRank(rankCount - 1), offsetFromCentreLine: 0 },
      count: waitingItemCount - shownItemCount,
    },
  };
}

/** Two by two from the station; the last one of an odd count lies in the middle of the belt. */
function pileSpots(shownItemCount: number, distanceOfRank: (rank: number) => number): BeltSpot[] {
  return Array.from({ length: shownItemCount }, (_, index) => {
    const isFirstOfRank = index % ITEM_COUNT_ACROSS_BELT === 0;
    const isAloneInRank = isFirstOfRank && index === shownItemCount - 1;
    let offsetFromCentreLine = ITEM_LANE_OFFSET;
    if (isFirstOfRank) {
      offsetFromCentreLine = -ITEM_LANE_OFFSET;
    }
    if (isAloneInRank) {
      offsetFromCentreLine = 0;
    }
    return { distanceBeforeStation: distanceOfRank(Math.floor(index / ITEM_COUNT_ACROSS_BELT)), offsetFromCentreLine };
  });
}
