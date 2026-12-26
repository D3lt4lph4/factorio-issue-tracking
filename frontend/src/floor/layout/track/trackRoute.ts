// The routing rule: every way a track may take through the corridors from one factory to another and back.
import { TRACK_CLEARANCE, TRACK_PITCH } from "../floorMeasures";
import type { Point } from "../geometry";
import type { ZoneGrid, ZoneSpan } from "../zone/zoneGrid";
import { type Corridor, type CorridorRun, corridorsCrossing, isSameCorridor, type RunEnd, runLength, spansAlong } from "./corridor";
import { CorridorSide } from "./CorridorSide";
import { type DirectRun, directRunBetween, endAtGate } from "./directRun";
import { type Gate, gatesOfTrack } from "./gate";
import { LaneSide } from "./LaneSide";
import { TrackDirection } from "./TrackDirection";
import type { FactoryLink } from "./trackOrder";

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

/** The gate a track leaves a factory by, and the one it enters the next by. */
export interface GatePair {
  fromGate: Gate;
  toGate: Gate;
}

/**
 * Every route the routing rule allows. A track leaves a factory by one gate, comes back to it by the opposite one, and between the two runs only in
 * corridors, each time in a lane of its own. From one gate to another it may take any of these ways:
 * - both gates open on the same corridor: along that corridor;
 * - on an upright corridor and a level one: along the first, then along the second where they cross; or along two other corridors in between, which
 *   leads round the factories in the way;
 * - on two corridors side by side: along the first, a corridor crossing both, then the second.
 * Two gates facing each other across one corridor may also be joined straight across it (a direct run). The trains may pass through the second
 * factory either way round.
 */
export function routesOfLink(factoryLink: FactoryLink, zoneGrid: ZoneGrid): TrackRoute[] {
  const { firstTrackedFactory, secondTrackedFactory, trackPositionInFirst, trackPositionInSecond }: FactoryLink = factoryLink;
  const [firstGateOfFirst, secondGateOfFirst]: [Gate, Gate] = gatesOfTrack(firstTrackedFactory, trackPositionInFirst, zoneGrid);
  const [firstGateOfSecond, secondGateOfSecond]: [Gate, Gate] = gatesOfTrack(secondTrackedFactory, trackPositionInSecond, zoneGrid);
  const routesPassingSecond = ({ gateIntoSecond, gateOutOfSecond }: Record<"gateIntoSecond" | "gateOutOfSecond", Gate>): TrackRoute[] => {
    const passesSecondBackwards: boolean = gateIntoSecond === secondGateOfSecond;
    const corridorRunsOfWaysBack: CorridorRun[][] = waysBetween({ fromGate: gateOutOfSecond, toGate: firstGateOfFirst }, zoneGrid);
    return waysBetween({ fromGate: secondGateOfFirst, toGate: gateIntoSecond }, zoneGrid).flatMap((corridorRunsOut: CorridorRun[]): TrackRoute[] =>
      corridorRunsOfWaysBack.map((corridorRunsBack: CorridorRun[]): TrackRoute => ({ factoryLink, corridorRunsOut, passesSecondBackwards, corridorRunsBack })),
    );
  };
  return [
    ...routesPassingSecond({ gateIntoSecond: firstGateOfSecond, gateOutOfSecond: secondGateOfSecond }),
    ...routesPassingSecond({ gateIntoSecond: secondGateOfSecond, gateOutOfSecond: firstGateOfSecond }),
  ];
}

export function corridorRunsOf({ corridorRunsOut, corridorRunsBack }: TrackRoute): CorridorRun[] {
  return [...corridorRunsOut, ...corridorRunsBack];
}

/** Measured with the corridors at their base width and every lane where it would lie alone, so that it does not depend on the other tracks. */
export function routeLength(trackRoute: TrackRoute): number {
  return corridorRunsOf(trackRoute).reduce((totalLength: number, corridorRun: CorridorRun): number => totalLength + runLength(corridorRun), 0);
}

type RunWithoutEnds = Omit<CorridorRun, "runEnds">;

/** Every way the routing rule allows from one gate to another. */
function waysBetween(gatePair: GatePair, zoneGrid: ZoneGrid): CorridorRun[][] {
  const { fromGate, toGate }: GatePair = gatePair;
  const fromRun: RunWithoutEnds = { corridor: fromGate.corridor, laneSide: fromGate.corridorSide };
  const toRun: RunWithoutEnds = { corridor: toGate.corridor, laneSide: toGate.corridorSide };
  if (fromGate.corridor.direction !== toGate.corridor.direction) {
    const corridorRunsRound: CorridorRun[][] = corridorPairsRound(fromGate.corridor, toGate.corridor, zoneGrid).map(([corridorAfterFrom, corridorBeforeTo]: [Corridor, Corridor]): CorridorRun[] =>
      measuredRuns(gatePair, [fromRun, { corridor: corridorAfterFrom, laneSide: LaneSide.Middle }, { corridor: corridorBeforeTo, laneSide: LaneSide.Middle }, toRun], zoneGrid),
    );
    return [measuredRuns(gatePair, [fromRun, toRun], zoneGrid), ...corridorRunsRound];
  }
  const isAlongOneCorridor: boolean = isSameCorridor(fromGate.corridor, toGate.corridor);
  if (isAlongOneCorridor && fromGate.corridorSide === toGate.corridorSide) {
    return [measuredRuns(gatePair, [fromRun], zoneGrid)];
  }
  const corridorRunsAround: CorridorRun[][] = corridorsCrossing(fromGate.corridor, zoneGrid).map((crossingCorridor: Corridor): CorridorRun[] =>
    measuredRuns(gatePair, [fromRun, { corridor: crossingCorridor, laneSide: LaneSide.Middle }, toRun], zoneGrid),
  );
  const directRun: DirectRun | null = isAlongOneCorridor ? directRunBetween(fromGate, toGate) : null;
  return directRun ? [[directRun], ...corridorRunsAround] : corridorRunsAround;
}

/** The two corridors a track may take between two that cross each other, the one crossing the first of these before the one crossing the second. */
function corridorPairsRound(fromCorridor: Corridor, toCorridor: Corridor, zoneGrid: ZoneGrid): [Corridor, Corridor][] {
  const corridorsAfterFrom: Corridor[] = corridorsCrossing(fromCorridor, zoneGrid).filter((corridor: Corridor): boolean => !isSameCorridor(corridor, toCorridor));
  const corridorsBeforeTo: Corridor[] = corridorsCrossing(toCorridor, zoneGrid).filter((corridor: Corridor): boolean => !isSameCorridor(corridor, fromCorridor));
  return corridorsAfterFrom.flatMap((corridorAfterFrom: Corridor): [Corridor, Corridor][] => corridorsBeforeTo.map((corridorBeforeTo: Corridor): [Corridor, Corridor] => [corridorAfterFrom, corridorBeforeTo]));
}

/** Each run ends where the track turns out of its lane: at a gate, or into the lane of the run before or after it. */
function measuredRuns(gatePair: GatePair, runsWithoutEnds: RunWithoutEnds[], zoneGrid: ZoneGrid): CorridorRun[] {
  const cornerPoints: Point[] = cornersBetweenGates(gatePair, runsWithoutEnds, (runWithoutEnds: RunWithoutEnds): number => expectedLanePosition(runWithoutEnds, zoneGrid));
  return runsWithoutEnds.map((runWithoutEnds: RunWithoutEnds, runIndex: number): CorridorRun => {
    const isFirstRun: boolean = runIndex === 0;
    const isLastRun: boolean = runIndex === runsWithoutEnds.length - 1;
    const endCornerIndex: number = runIndex + 1;
    const endTowards = (cornerPoint: Point, nextCornerPoint: Point): RunEnd => endAtCorner(runWithoutEnds.corridor, cornerPoint, nextCornerPoint);
    return {
      ...runWithoutEnds,
      runEnds: [
        isFirstRun ? endAtGate(gatePair.fromGate) : endTowards(cornerPoints[runIndex]!, cornerPoints[runIndex - 1]!),
        isLastRun ? endAtGate(gatePair.toGate) : endTowards(cornerPoints[endCornerIndex]!, cornerPoints[endCornerIndex + 1]!),
      ],
    };
  });
}

/** `nextCornerPoint` lies across the corridor from `cornerPoint`, where the track turns out of it. */
function endAtCorner({ direction }: Corridor, cornerPoint: Point, nextCornerPoint: Point): RunEnd {
  if (direction === TrackDirection.Upright) {
    return { positionAlongCorridor: cornerPoint.y, corridorSideTurnedTo: nextCornerPoint.x < cornerPoint.x ? CorridorSide.Before : CorridorSide.After };
  }
  return { positionAlongCorridor: cornerPoint.x, corridorSideTurnedTo: nextCornerPoint.y < cornerPoint.y ? CorridorSide.Before : CorridorSide.After };
}

/** Where a lane would lie if no other track ran on its side of the corridor. At the edge of the floor the middle lanes come right after the side one. */
function expectedLanePosition({ corridor: { direction, corridorNumber }, laneSide }: RunWithoutEnds, zoneGrid: ZoneGrid): number {
  const zoneSpans: ZoneSpan[] = spansAlong(direction, zoneGrid);
  const zoneSpanBefore: ZoneSpan | undefined = zoneSpans[corridorNumber - 1];
  const zoneSpanAfter: ZoneSpan | undefined = zoneSpans[corridorNumber];
  const distanceFromZone: number = laneSide === LaneSide.Middle ? TRACK_CLEARANCE + TRACK_PITCH : TRACK_CLEARANCE;
  if (!zoneSpanBefore || laneSide === LaneSide.After) {
    return zoneSpanAfter!.startPosition - distanceFromZone;
  }
  if (!zoneSpanAfter || laneSide === LaneSide.Before) {
    return zoneSpanBefore.endPosition + distanceFromZone;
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
  let positionAlongCorridor: number = fromGate.positionAlongCorridor;
  for (const corridorRun of corridorRuns) {
    const lanePosition: number = lanePositionOf(corridorRun);
    cornerPoints.push(pointInCorridor(corridorRun.corridor, lanePosition, positionAlongCorridor));
    // Where a track leaves a lane for the next one, its place across the first corridor is its place along the second.
    positionAlongCorridor = lanePosition;
  }
  const lastRun: Run = corridorRuns.at(-1)!;
  cornerPoints.push(pointInCorridor(lastRun.corridor, positionAlongCorridor, toGate.positionAlongCorridor));
  return cornerPoints;
}

function pointInCorridor({ direction }: Corridor, positionAcrossCorridor: number, positionAlongCorridor: number): Point {
  return direction === TrackDirection.Upright ? { x: positionAcrossCorridor, y: positionAlongCorridor } : { x: positionAlongCorridor, y: positionAcrossCorridor };
}
