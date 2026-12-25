// The way of every track through the corridors: the routing rule, and the only place that decides it.
import { TRACK_CLEARANCE } from "../floorMeasures";
import type { Point } from "../geometry";
import { layZoneGrid, NO_LANES, type ZoneGrid } from "../zone/zoneGrid";
import { compareColumnThenRow, compareRowThenColumn } from "../zone/zoneOrder";
import { type Corridor, type CorridorRun, corridorsCrossing, isSameCorridor, spansAlong } from "./corridor";
import { type DirectRun, directRunBetween, isDirectRun, withDirectRun } from "./directRun";
import { type Gate, gatesOfTrack, type TrackedFactory } from "./gate";

/** Two factories linked by a track, and which of the tracks of each it is. */
export interface FactoryLink {
  firstTrackedFactory: TrackedFactory;
  secondTrackedFactory: TrackedFactory;
  /** Among `centreLinePositions` of the first factory, and of the second. */
  trackPositionInFirst: number;
  trackPositionInSecond: number;
}

/** The way of one closed track, as its trains run it. They pass through the first factory from its first gate (west or north) to its second. */
export interface TrackRoute {
  factoryLink: FactoryLink;
  /** From the second gate of the first factory to the second factory. */
  corridorRunsOut: CorridorRun[];
  /** The trains pass through the second factory from its second gate (east or south) to its first. */
  passesSecondBackwards: boolean;
  /** From the second factory back to the first gate of the first. */
  corridorRunsBack: CorridorRun[];
}

/** The ways of all the tracks, with the direct runs of each corridor in the order of their lanes. */
export interface TrackRoutes {
  trackRoutes: TrackRoute[];
  directRuns: DirectRun[];
}

/** The gate a track leaves a factory by, and the one it enters the next by. */
export interface GatePair {
  fromGate: Gate;
  toGate: Gate;
}

/** One link per pair of factories, in the order of the factories. */
function linksBetween(trackedFactories: TrackedFactory[]): FactoryLink[] {
  return trackedFactories.flatMap((firstTrackedFactory, factoryIndex) =>
    trackedFactories.slice(factoryIndex + 1).map((secondTrackedFactory) => ({
      firstTrackedFactory,
      secondTrackedFactory,
      trackPositionInFirst: trackPositionTo(secondTrackedFactory, firstTrackedFactory, trackedFactories),
      trackPositionInSecond: trackPositionTo(firstTrackedFactory, secondTrackedFactory, trackedFactories),
    })),
  );
}

/**
 * The tracks of a factory come in the order of the zones they lead to, so that few of them cross on the way out: from top to bottom in a train
 * station, from left to right in a yard.
 */
function trackPositionTo(linkedTrackedFactory: TrackedFactory, trackedFactory: TrackedFactory, trackedFactories: TrackedFactory[]): number {
  const compareZones = trackedFactory.tracksInsideFactory.direction === "level" ? compareRowThenColumn : compareColumnThenRow;
  const linkedTrackedFactories = trackedFactories
    .filter((otherTrackedFactory) => otherTrackedFactory !== trackedFactory)
    .sort(({ zone }, { zone: otherZone }) => compareZones(zone, otherZone));
  return linkedTrackedFactories.indexOf(linkedTrackedFactory);
}

/**
 * The routing rule. A track leaves a factory by one gate, comes back to it by the opposite one, and between the two runs only in corridors, each
 * time in a lane of its own. From one gate to another it takes the shortest of these ways:
 * - both gates open on the same corridor: along that corridor;
 * - on an upright corridor and a level one: along the first, then along the second where they cross;
 * - on two corridors side by side: along the first, a corridor crossing both, then the second.
 * Two gates facing each other across one corridor may also be joined straight across it (a direct run), unless that would put two tracks on the
 * same rails: the track then goes around by a crossing corridor. Of the two ways round the second factory, the shorter track is kept.
 * Lengths are measured with the corridors at their base width, so that the choice does not depend on the lanes it leads to.
 */
export function routeTracks(trackedFactories: TrackedFactory[]): TrackRoutes {
  const zoneGrid = layZoneGrid(trackedFactories, NO_LANES);
  const trackRoutes: TrackRoute[] = [];
  let directRuns: DirectRun[] = [];
  for (const factoryLink of linksBetween(trackedFactories)) {
    const trackRoute = shortestTrackRoute(factoryLink, zoneGrid, directRuns);
    trackRoutes.push(trackRoute);
    for (const directRun of [...trackRoute.corridorRunsOut, ...trackRoute.corridorRunsBack].filter(isDirectRun)) {
      // The way was allowed with the direct runs so far, and the two ways of one track never cross the same corridor: its gates open on two.
      directRuns = withDirectRun(directRuns, directRun)!;
    }
  }
  return { trackRoutes, directRuns };
}

function shortestTrackRoute(factoryLink: FactoryLink, zoneGrid: ZoneGrid, directRuns: DirectRun[]): TrackRoute {
  const { firstTrackedFactory, secondTrackedFactory, trackPositionInFirst, trackPositionInSecond } = factoryLink;
  const [firstGateOfFirst, secondGateOfFirst] = gatesOfTrack(firstTrackedFactory, trackPositionInFirst, zoneGrid);
  const [firstGateOfSecond, secondGateOfSecond] = gatesOfTrack(secondTrackedFactory, trackPositionInSecond, zoneGrid);
  const shortestWayBetween = (fromGate: Gate, toGate: Gate) => shortestOf(waysBetween({ fromGate, toGate }, zoneGrid, directRuns), lengthOfRuns);
  const trackRouteForwards = {
    factoryLink,
    corridorRunsOut: shortestWayBetween(secondGateOfFirst, firstGateOfSecond),
    passesSecondBackwards: false,
    corridorRunsBack: shortestWayBetween(secondGateOfSecond, firstGateOfFirst),
  };
  const trackRouteBackwards = {
    factoryLink,
    corridorRunsOut: shortestWayBetween(secondGateOfFirst, secondGateOfSecond),
    passesSecondBackwards: true,
    corridorRunsBack: shortestWayBetween(firstGateOfSecond, firstGateOfFirst),
  };
  return shortestOf([trackRouteForwards, trackRouteBackwards], ({ corridorRunsOut, corridorRunsBack }) => lengthOfRuns(corridorRunsOut) + lengthOfRuns(corridorRunsBack));
}

/** The first of the shortest ones, so that the same configuration always gives the same tracks. */
function shortestOf<Way>(ways: Way[], lengthOf: (way: Way) => number): Way {
  return ways.reduce((shortestWay, way) => (lengthOf(way) < lengthOf(shortestWay) ? way : shortestWay));
}

function lengthOfRuns(corridorRuns: CorridorRun[]): number {
  return corridorRuns.reduce((totalLength, { runLength }) => totalLength + runLength, 0);
}

/** Every way the routing rule allows from one gate to another. */
function waysBetween(gatePair: GatePair, zoneGrid: ZoneGrid, directRuns: DirectRun[]): CorridorRun[][] {
  const { fromGate, toGate } = gatePair;
  const fromRun = { corridor: fromGate.corridor, laneSide: fromGate.corridorSide };
  const toRun = { corridor: toGate.corridor, laneSide: toGate.corridorSide };
  if (fromGate.corridor.direction !== toGate.corridor.direction) {
    return [measuredRuns(gatePair, [fromRun, toRun], zoneGrid)];
  }
  const isAlongOneCorridor = isSameCorridor(fromGate.corridor, toGate.corridor);
  if (isAlongOneCorridor && fromGate.corridorSide === toGate.corridorSide) {
    return [measuredRuns(gatePair, [fromRun], zoneGrid)];
  }
  const corridorRunsAround = corridorsCrossing(fromGate.corridor, zoneGrid).map((crossingCorridor) =>
    measuredRuns(gatePair, [fromRun, { corridor: crossingCorridor, laneSide: "middle" }, toRun], zoneGrid),
  );
  const directRun = isAlongOneCorridor ? directRunBetween(fromGate, toGate) : null;
  return directRun && withDirectRun(directRuns, directRun) ? [[directRun], ...corridorRunsAround] : corridorRunsAround;
}

function measuredRuns(gatePair: GatePair, runsWithoutLength: Omit<CorridorRun, "runLength">[], zoneGrid: ZoneGrid): CorridorRun[] {
  const cornerPoints = cornersBetweenGates(gatePair, runsWithoutLength, ({ corridor }) => middleOfCorridor(corridor, zoneGrid));
  return runsWithoutLength.map((runWithoutLength, runIndex) => {
    const startPoint = cornerPoints[runIndex]!;
    const endPoint = cornerPoints[runIndex + 1]!;
    // A run is level or upright: one of the two differences is zero.
    return { ...runWithoutLength, runLength: Math.abs(endPoint.x - startPoint.x) + Math.abs(endPoint.y - startPoint.y) };
  });
}

/** Of a corridor at the edge of the floor, where its first lane is. */
function middleOfCorridor({ direction, corridorNumber }: Corridor, zoneGrid: ZoneGrid): number {
  const zoneSpans = spansAlong(direction, zoneGrid);
  const zoneSpanBefore = zoneSpans[corridorNumber - 1];
  const zoneSpanAfter = zoneSpans[corridorNumber];
  if (!zoneSpanBefore) {
    return zoneSpanAfter!.startPosition - TRACK_CLEARANCE;
  }
  if (!zoneSpanAfter) {
    return zoneSpanBefore.endPosition + TRACK_CLEARANCE;
  }
  return (zoneSpanBefore.endPosition + zoneSpanAfter.startPosition) / 2;
}

/**
 * The corners of a track from one gate to another: where it turns from the first gate into its first lane, from each lane into the next, and from
 * the last lane towards the other gate. `lanePositionOf` gives the centre line of a lane, across its corridor.
 */
export function cornersBetweenGates<Run extends Pick<CorridorRun, "corridor">>(
  { fromGate, toGate }: GatePair,
  corridorRuns: Run[],
  lanePositionOf: (corridorRun: Run) => number,
): Point[] {
  const cornerPoints: Point[] = [];
  let positionAlongCorridor = fromGate.positionAlongCorridor;
  for (const corridorRun of corridorRuns) {
    const lanePosition = lanePositionOf(corridorRun);
    cornerPoints.push(pointInCorridor(corridorRun.corridor, lanePosition, positionAlongCorridor));
    // Where a track leaves a lane for the next one, its place across the first corridor is its place along the second.
    positionAlongCorridor = lanePosition;
  }
  const lastRun = corridorRuns.at(-1)!;
  cornerPoints.push(pointInCorridor(lastRun.corridor, positionAlongCorridor, toGate.positionAlongCorridor));
  return cornerPoints;
}

function pointInCorridor({ direction }: Corridor, positionAcrossCorridor: number, positionAlongCorridor: number): Point {
  return direction === "upright" ? { x: positionAcrossCorridor, y: positionAlongCorridor } : { x: positionAlongCorridor, y: positionAcrossCorridor };
}
