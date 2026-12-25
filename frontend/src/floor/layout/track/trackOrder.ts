// The order of the tracks inside each factory: the only place that decides which of its tracks leads to which of the factories it is linked to.
import { compareColumnThenRow, compareRowThenColumn } from "../zone/zoneOrder";
import { type CorridorRun, isSameCorridor } from "./corridor";
import type { TrackedFactory } from "./gate";
import { linkedFactoryPairs } from "./linkedFactoryPairs";
import { fewestCrossings } from "./runCrossing";

/** Two factories linked by a track, and which of the tracks of each it is. */
export interface FactoryLink {
  firstTrackedFactory: TrackedFactory;
  secondTrackedFactory: TrackedFactory;
  /** Among `centreLinePositions` of the first factory, and of the second. */
  trackPositionInFirst: number;
  trackPositionInSecond: number;
}

/**
 * One link per pair of factories linked by a track, in the order of the chain they form.
 * The two tracks of a factory come in the order of the zones they lead to, unless they would cross each other less often the other way round.
 * The zones alone do not tell: a track to a factory in the same zone row may leave over the top or under the bottom. So the way of both tracks is
 * looked up in each order (`corridorRunsOfLink`), factory by factory along the chain, those further on still in the order of the zones.
 */
export function orderTracks(trackedFactories: TrackedFactory[], corridorRunsOfLink: (factoryLink: FactoryLink) => CorridorRun[]): FactoryLink[] {
  const [firstFactoryLink, ...nextFactoryLinks] = linksInZoneOrder(trackedFactories);
  if (!firstFactoryLink) {
    return [];
  }
  const orderedFactoryLinks = [firstFactoryLink];
  for (const nextFactoryLink of nextFactoryLinks) {
    const linksOfFactory: LinksOfFactory = [orderedFactoryLinks.pop()!, nextFactoryLink];
    const swappedLinksOfFactory = withTracksSwapped(linksOfFactory);
    const crossesLessWhenSwapped = crossingCountBetween(swappedLinksOfFactory, corridorRunsOfLink) < crossingCountBetween(linksOfFactory, corridorRunsOfLink);
    orderedFactoryLinks.push(...(crossesLessWhenSwapped ? swappedLinksOfFactory : linksOfFactory));
  }
  return orderedFactoryLinks;
}

/** From top to bottom in a train station, from left to right in a yard. */
function linksInZoneOrder(trackedFactories: TrackedFactory[]): FactoryLink[] {
  const factoryPairs = linkedFactoryPairs(trackedFactories);
  return factoryPairs.map(([firstTrackedFactory, secondTrackedFactory]) => ({
    firstTrackedFactory,
    secondTrackedFactory,
    trackPositionInFirst: trackPositionTo(secondTrackedFactory, firstTrackedFactory, factoryPairs),
    trackPositionInSecond: trackPositionTo(firstTrackedFactory, secondTrackedFactory, factoryPairs),
  }));
}

function trackPositionTo(linkedTrackedFactory: TrackedFactory, trackedFactory: TrackedFactory, factoryPairs: [TrackedFactory, TrackedFactory][]): number {
  const compareZones = trackedFactory.tracksInsideFactory.direction === "level" ? compareRowThenColumn : compareColumnThenRow;
  const linkedTrackedFactories = factoryPairs
    .filter((factoryPair) => factoryPair.includes(trackedFactory))
    .map(([factory, nextFactory]) => (factory === trackedFactory ? nextFactory : factory))
    .sort(({ zone }, { zone: otherZone }) => compareZones(zone, otherZone));
  return linkedTrackedFactories.indexOf(linkedTrackedFactory);
}

/** The links of a factory in the middle of the chain: it is the second factory of the one that reaches it, and the first of the one that leaves it. */
type LinksOfFactory = [FactoryLink, FactoryLink];

function withTracksSwapped([reachingFactoryLink, leavingFactoryLink]: LinksOfFactory): LinksOfFactory {
  return [
    { ...reachingFactoryLink, trackPositionInSecond: leavingFactoryLink.trackPositionInFirst },
    { ...leavingFactoryLink, trackPositionInFirst: reachingFactoryLink.trackPositionInSecond },
  ];
}

/** Counted in the corridors both tracks run in, each pair of runs in the better order of their lanes. */
function crossingCountBetween([reachingFactoryLink, leavingFactoryLink]: LinksOfFactory, corridorRunsOfLink: (factoryLink: FactoryLink) => CorridorRun[]): number {
  const corridorRunsLeaving = corridorRunsOfLink(leavingFactoryLink);
  return corridorRunsOfLink(reachingFactoryLink)
    .flatMap((corridorRun) =>
      corridorRunsLeaving.filter(({ corridor }) => isSameCorridor(corridor, corridorRun.corridor)).map((otherCorridorRun) => fewestCrossings(corridorRun, otherCorridorRun)),
    )
    .reduce((totalCount, pairCount) => totalCount + pairCount, 0);
}
