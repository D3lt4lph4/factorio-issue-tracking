// How far a movement has come when it speeds up over the first half of its time and slows down over the second, along a cubic curve.

/** A movement speeds up until here and slows down after. */
const HALFWAY_SHARE: number = 0.5;
const EASING_POWER: number = 3;
/** Makes the first half of the curve end where the second one starts: half the way at half the time. */
const EASING_SCALE: number = 4;

/** `share` is the part of the time that has passed, 0 to 1; gives the part of the way covered. */
export function cubicEasedShare(share: number): number {
  return share < HALFWAY_SHARE ? EASING_SCALE * share * share * share : 1 - Math.pow(-2 * share + 2, EASING_POWER) / 2;
}
