// The order of the tracks inside each factory: which of its tracks may lead to which of the factories it is linked to.
import type { Zone } from "../../../api/generated/Zone";
import { compareColumnThenRow, compareRowThenColumn } from "../zone/zoneOrder";
import type { TrackedFactory } from "./gate";
import { TrackDirection } from "./TrackDirection";

/** Two factories linked by a track, and which of the tracks of each it is. */
export interface FactoryLink {
  firstTrackedFactory: TrackedFactory;
  secondTrackedFactory: TrackedFactory;
  /** Among `centreLinePositions` of the first factory, and of the second. */
  trackPositionInFirst: number;
  trackPositionInSecond: number;
}

/**
 * One link per pair of factories linked by a track, in the order of the chain they form. The two tracks of a factory come in the order of the zones
 * they lead to: from top to bottom in a train station, from left to right in a yard.
 */
export function linksInZoneOrder(trackedFactories: TrackedFactory[], linkedFactoryKeyPairs: [string, string][]): FactoryLink[] {
  const trackedFactoryOf = (factoryKey: string): TrackedFactory => trackedFactories.find((trackedFactory: TrackedFactory): boolean => trackedFactory.factoryKey === factoryKey)!;
  const factoryPairs: [TrackedFactory, TrackedFactory][] = linkedFactoryKeyPairs.map(([firstFactoryKey, secondFactoryKey]: [string, string]): [TrackedFactory, TrackedFactory] => [
    trackedFactoryOf(firstFactoryKey),
    trackedFactoryOf(secondFactoryKey),
  ]);
  return factoryPairs.map(([firstTrackedFactory, secondTrackedFactory]: [TrackedFactory, TrackedFactory]): FactoryLink => ({
    firstTrackedFactory,
    secondTrackedFactory,
    trackPositionInFirst: trackPositionTo(secondTrackedFactory, firstTrackedFactory, factoryPairs),
    trackPositionInSecond: trackPositionTo(firstTrackedFactory, secondTrackedFactory, factoryPairs),
  }));
}

function trackPositionTo(linkedTrackedFactory: TrackedFactory, trackedFactory: TrackedFactory, factoryPairs: [TrackedFactory, TrackedFactory][]): number {
  const compareZones: (zone: Zone, otherZone: Zone) => number = trackedFactory.tracksInsideFactory.direction === TrackDirection.Level ? compareRowThenColumn : compareColumnThenRow;
  const linkedTrackedFactories: TrackedFactory[] = factoryPairs
    .filter((factoryPair: [TrackedFactory, TrackedFactory]): boolean => factoryPair.includes(trackedFactory))
    .map(([factory, nextFactory]: [TrackedFactory, TrackedFactory]): TrackedFactory => (factory === trackedFactory ? nextFactory : factory))
    .sort(({ zone }: TrackedFactory, { zone: otherZone }: TrackedFactory): number => compareZones(zone, otherZone));
  return linkedTrackedFactories.indexOf(linkedTrackedFactory);
}

/**
 * The link of the next track of the chain with each of the two orders its second factory allows, the order of the zones first. In its first factory
 * it is the track that `reachingFactoryLink`, the link of the track before it, leaves free.
 */
export function linksOfNextTrack(nextFactoryLink: FactoryLink, reachingFactoryLink: FactoryLink | undefined): FactoryLink[] {
  const trackPositionInFirst: number = reachingFactoryLink ? otherTrackPosition(reachingFactoryLink.trackPositionInSecond) : nextFactoryLink.trackPositionInFirst;
  const factoryLink: FactoryLink = { ...nextFactoryLink, trackPositionInFirst };
  const isLastFactoryOfChain: boolean = nextFactoryLink.secondTrackedFactory.tracksInsideFactory.centreLinePositions.length === 1;
  return isLastFactoryOfChain ? [factoryLink] : [factoryLink, { ...factoryLink, trackPositionInSecond: otherTrackPosition(factoryLink.trackPositionInSecond) }];
}

/** A factory in the middle of the chain has two tracks. */
function otherTrackPosition(trackPosition: number): number {
  return trackPosition === 0 ? 1 : 0;
}
