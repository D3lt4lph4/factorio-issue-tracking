// How often the tracks of a floor cross, counted on the tracks as they lie.
import type { TrackLayout } from "./trackLayout";
import { isLevel, sidesOf, type TrackSide } from "./trackSide";

export interface TrackCrossingCounts {
  /** Of a track with itself, and of the two tracks of one factory with each other. */
  crossingCountWithinFactories: number;
  /** Of two tracks that have no factory in common. */
  crossingCountBetweenFactories: number;
}

/** `trackLayouts` in the order of the chain: only a track and the next one share a factory. */
export function countTrackCrossings(trackLayouts: TrackLayout[]): TrackCrossingCounts {
  const trackSidesByTrack: TrackSide[][] = trackLayouts.map(sidesOf);
  let crossingCountWithinFactories: number = 0;
  let crossingCountBetweenFactories: number = 0;
  trackSidesByTrack.forEach((trackSides: TrackSide[], trackIndex: number): void => {
    const [nextTrackSides = [], ...trackSidesFurtherOn]: TrackSide[][] = trackSidesByTrack.slice(trackIndex + 1);
    crossingCountWithinFactories += selfCrossingCount(trackSides) + crossingCountBetween(trackSides, nextTrackSides);
    crossingCountBetweenFactories += crossingCountBetween(trackSides, trackSidesFurtherOn.flat());
  });
  return { crossingCountWithinFactories, crossingCountBetweenFactories };
}

function selfCrossingCount(trackSides: TrackSide[]): number {
  return crossingCountBetween(trackSides.filter(isLevel), trackSides.filter((trackSide: TrackSide): boolean => !isLevel(trackSide)));
}

function crossingCountBetween(trackSides: TrackSide[], otherTrackSides: TrackSide[]): number {
  return trackSides.reduce((totalCount: number, trackSide: TrackSide): number => totalCount + otherTrackSides.filter((otherTrackSide: TrackSide): boolean => cross(trackSide, otherTrackSide)).length, 0);
}

/** Two sides that only meet at a corner do not cross. */
function cross(trackSide: TrackSide, otherTrackSide: TrackSide): boolean {
  if (isLevel(trackSide) === isLevel(otherTrackSide)) {
    return false;
  }
  const [levelTrackSide, uprightTrackSide]: [TrackSide, TrackSide] = isLevel(trackSide) ? [trackSide, otherTrackSide] : [otherTrackSide, trackSide];
  return (
    isBetween(uprightTrackSide.fromPoint.x, levelTrackSide.fromPoint.x, levelTrackSide.toPoint.x) && isBetween(levelTrackSide.fromPoint.y, uprightTrackSide.fromPoint.y, uprightTrackSide.toPoint.y)
  );
}

function isBetween(position: number, endPosition: number, otherEndPosition: number): boolean {
  return position > Math.min(endPosition, otherEndPosition) && position < Math.max(endPosition, otherEndPosition);
}
