// The route every track of the floor takes, among those the routing rule allows, and which of the tracks of each factory it is.
import { layZoneGrid, NO_LANES, type ZoneGrid } from "../zone/zoneGrid";
import type { TrackedFactory } from "./gate";
import { layTracks } from "./laidTracks";
import { countTrackCrossings, type TrackCrossingCounts } from "./trackCrossing";
import { type FactoryLink, linksInZoneOrder, linksOfNextTrack } from "./trackOrder";
import { routeLength, routesOfLink, type TrackRoute } from "./trackRoute";

/**
 * How many of the best choices for the first tracks of the chain are carried on to the next track. The best one alone can leave the next track no
 * way without a crossing. Of 1116 made-up floors of two to five factories, 8 leave 6 floors with a crossing, 4 leave 8 and 16 leave 4; the time
 * taken grows with it.
 */
const KEPT_CHOICE_COUNT: number = 8;
/** Carried on in a second search, made only when the first leaves a track crossing itself or the other track of a factory: 3 of 2000 larger floors. */
const KEPT_CHOICE_COUNT_WHEN_CROSSING: number = 32;

/** A route for each of the first tracks of the chain. */
interface RouteChoice {
  trackRoutes: TrackRoute[];
  trackCrossingCounts: TrackCrossingCounts;
  /** Of all the routes together. */
  totalLength: number;
}

const NOTHING_CHOSEN: RouteChoice = { trackRoutes: [], trackCrossingCounts: { crossingCountWithinFactories: 0, crossingCountBetweenFactories: 0 }, totalLength: 0 };

/**
 * One route per pair of `linkedFactoryKeyPairs`, in the order of the chain. First of all a track should not cross itself nor the other track of a factory
 * it passes; then the tracks should cross as little as they can; then they should be short.
 * The routes are chosen track by track along the chain, always from the best few choices for the tracks before.
 */
export function routeTracks(trackedFactories: TrackedFactory[], linkedFactoryKeyPairs: [string, string][]): TrackRoute[] {
  const factoryLinks: FactoryLink[] = linksInZoneOrder(trackedFactories, linkedFactoryKeyPairs);
  const routeChoice: RouteChoice = bestRouteChoice(factoryLinks, { trackedFactories, keptChoiceCount: KEPT_CHOICE_COUNT });
  if (routeChoice.trackCrossingCounts.crossingCountWithinFactories === 0) {
    return routeChoice.trackRoutes;
  }
  return bestRouteChoice(factoryLinks, { trackedFactories, keptChoiceCount: KEPT_CHOICE_COUNT_WHEN_CROSSING }).trackRoutes;
}

function bestRouteChoice(factoryLinks: FactoryLink[], { trackedFactories, keptChoiceCount }: { trackedFactories: TrackedFactory[]; keptChoiceCount: number }): RouteChoice {
  const zoneGrid: ZoneGrid = layZoneGrid(trackedFactories, NO_LANES);
  const bestRouteChoices: RouteChoice[] = factoryLinks.reduce(
    (routeChoices: RouteChoice[], factoryLink: FactoryLink): RouteChoice[] => {
      const continuedRouteChoices: RouteChoice[] = routeChoices.flatMap((routeChoice: RouteChoice): RouteChoice[] => continuationsOf(routeChoice, factoryLink, zoneGrid));
      return bestOf(continuedRouteChoices, { trackedFactories, keptChoiceCount });
    },
    [NOTHING_CHOSEN],
  );
  return bestRouteChoices[0]!;
}

/** The choice with every route the next track may take, its crossings not counted yet. */
function continuationsOf({ trackRoutes, trackCrossingCounts, totalLength }: RouteChoice, nextFactoryLink: FactoryLink, zoneGrid: ZoneGrid): RouteChoice[] {
  return linksOfNextTrack(nextFactoryLink, trackRoutes.at(-1)?.factoryLink)
    .flatMap((factoryLink: FactoryLink): TrackRoute[] => routesOfLink(factoryLink, zoneGrid))
    .map((trackRoute: TrackRoute): RouteChoice => ({ trackRoutes: [...trackRoutes, trackRoute], trackCrossingCounts, totalLength: totalLength + routeLength(trackRoute) }));
}

/**
 * The best choices, the best one first, with the crossings of their last track counted. That takes laying all the tracks, so it is done from the
 * most promising choice on, and stops at the first that would come after those already kept even if its last track crossed nothing.
 */
function bestOf(routeChoices: RouteChoice[], { trackedFactories, keptChoiceCount }: { trackedFactories: TrackedFactory[]; keptChoiceCount: number }): RouteChoice[] {
  let bestRouteChoices: RouteChoice[] = [];
  for (const routeChoice of [...routeChoices].sort(compareChoices)) {
    const worstKeptRouteChoice: RouteChoice | undefined = bestRouteChoices[keptChoiceCount - 1];
    if (worstKeptRouteChoice && compareChoices(worstKeptRouteChoice, routeChoice) <= 0) {
      break;
    }
    const trackCrossingCounts: TrackCrossingCounts = countTrackCrossings(layTracks(routeChoice.trackRoutes, trackedFactories).trackLayouts);
    bestRouteChoices = [...bestRouteChoices, { ...routeChoice, trackCrossingCounts }].sort(compareChoices).slice(0, keptChoiceCount);
  }
  return bestRouteChoices;
}

/** For sorting: negative when the first choice is the better one. Equal choices keep their order, so the same configuration always gives the same tracks. */
function compareChoices(routeChoice: RouteChoice, otherRouteChoice: RouteChoice): number {
  const { crossingCountWithinFactories, crossingCountBetweenFactories }: TrackCrossingCounts = routeChoice.trackCrossingCounts;
  const otherTrackCrossingCounts: TrackCrossingCounts = otherRouteChoice.trackCrossingCounts;
  if (crossingCountWithinFactories !== otherTrackCrossingCounts.crossingCountWithinFactories) {
    return crossingCountWithinFactories - otherTrackCrossingCounts.crossingCountWithinFactories;
  }
  if (crossingCountBetweenFactories !== otherTrackCrossingCounts.crossingCountBetweenFactories) {
    return crossingCountBetweenFactories - otherTrackCrossingCounts.crossingCountBetweenFactories;
  }
  return routeChoice.totalLength - otherRouteChoice.totalLength;
}
