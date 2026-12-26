// Where waiting items sit on the belt before a station: piled against the station's entrance, two across, the oldest nearest the entrance.
import {
  BELT_MAX_LENGTH,
  BELT_MIN_LENGTH,
  FREE_BELT_LENGTH_BEHIND_PILE,
  WORK_ITEM_LANE_OFFSET,
  WORK_ITEM_PITCH,
  WORK_ITEM_COUNT_ACROSS_BELT,
  PILE_GAP,
} from "../floorMeasures";

/** A belt long enough for its waiting items, between the minimum and maximum lengths, in whole tiles. */
export function beltLength(waitingWorkItemCount: number): number {
  const neededLength: number = PILE_GAP + Math.ceil(waitingWorkItemCount / WORK_ITEM_COUNT_ACROSS_BELT) * WORK_ITEM_PITCH + FREE_BELT_LENGTH_BEHIND_PILE;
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
export function beltPile(waitingWorkItemCount: number, lengthOfBelt: number): BeltPile {
  // A rank is the items side by side across the belt; the pile keeps its gap from both ends of the belt.
  const rankCount: number = Math.max(1, Math.floor((lengthOfBelt - 2 * PILE_GAP) / WORK_ITEM_PITCH));
  const distanceOfRank = (rank: number): number => PILE_GAP + WORK_ITEM_PITCH * (rank + 0.5);
  if (waitingWorkItemCount <= rankCount * WORK_ITEM_COUNT_ACROSS_BELT) {
    return { beltSpots: pileSpots(waitingWorkItemCount, distanceOfRank), overflow: null };
  }
  const shownWorkItemCount: number = (rankCount - 1) * WORK_ITEM_COUNT_ACROSS_BELT;
  return {
    beltSpots: pileSpots(shownWorkItemCount, distanceOfRank),
    overflow: {
      beltSpot: { distanceBeforeStation: distanceOfRank(rankCount - 1), offsetFromCentreLine: 0 },
      count: waitingWorkItemCount - shownWorkItemCount,
    },
  };
}

/** Two by two from the station; the last one of an odd count lies in the middle of the belt. */
function pileSpots(shownWorkItemCount: number, distanceOfRank: (rank: number) => number): BeltSpot[] {
  return Array.from({ length: shownWorkItemCount }, (_: undefined, index: number): BeltSpot => {
    const isFirstOfRank: boolean = index % WORK_ITEM_COUNT_ACROSS_BELT === 0;
    const isAloneInRank: boolean = isFirstOfRank && index === shownWorkItemCount - 1;
    let offsetFromCentreLine: number = WORK_ITEM_LANE_OFFSET;
    if (isFirstOfRank) {
      offsetFromCentreLine = -WORK_ITEM_LANE_OFFSET;
    }
    if (isAloneInRank) {
      offsetFromCentreLine = 0;
    }
    return { distanceBeforeStation: distanceOfRank(Math.floor(index / WORK_ITEM_COUNT_ACROSS_BELT)), offsetFromCentreLine };
  });
}
