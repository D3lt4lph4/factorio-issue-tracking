// The lanes of the corridors: which one each run of each track has, and where it lies. No two runs share a lane.
import { TRACK_CLEARANCE, TRACK_PITCH } from "../floorMeasures";
import type { CorridorLaneCounts, ZoneGrid, ZoneSpan } from "../zone/zoneGrid";
import { type Corridor, type CorridorRun, isSameCorridor, runLength, spansAlong } from "./corridor";
import { CorridorSide } from "./CorridorSide";
import { directRunsInLaneOrder, isDirectRun } from "./directRun";
import { LaneSide } from "./LaneSide";
import { crossingCount } from "./runCrossing";
import { TrackDirection } from "./TrackDirection";
import { corridorRunsOf, type TrackRoute } from "./trackRoute";

/** The runs of one corridor, each in its own lane. */
export interface CorridorLanes {
  corridor: Corridor;
  /** From the side before the corridor towards its middle. */
  corridorRunsBefore: CorridorRun[];
  /** From the side before the corridor to the side after it. */
  corridorRunsInMiddle: CorridorRun[];
  /** From the side after the corridor towards its middle. */
  corridorRunsAfter: CorridorRun[];
}

/**
 * The lanes of every corridor a track runs in: on each side from the factories towards the middle, in an order that keeps the runs from crossing where it can.
 * In the middle come the direct runs, in the order that keeps their rails apart, then the others.
 */
export function assignLanes(trackRoutes: TrackRoute[]): CorridorLanes[] {
  const corridorRuns: CorridorRun[] = trackRoutes.flatMap(corridorRunsOf);
  const corridors: Corridor[] = corridorRuns
    .map(({ corridor }: CorridorRun): Corridor => corridor)
    .filter((corridor: Corridor, position: number, allCorridors: Corridor[]): boolean => allCorridors.findIndex((otherCorridor: Corridor): boolean => isSameCorridor(corridor, otherCorridor)) === position);
  return corridors.map((corridor: Corridor): CorridorLanes => {
    const corridorRunsByLength: CorridorRun[] = corridorRuns.filter((corridorRun: CorridorRun): boolean => isSameCorridor(corridorRun.corridor, corridor)).sort((run: CorridorRun, otherRun: CorridorRun): number => runLength(run) - runLength(otherRun));
    const runsOnSide = (laneSide: CorridorRun["laneSide"]): CorridorRun[] => corridorRunsByLength.filter((corridorRun: CorridorRun): boolean => corridorRun.laneSide === laneSide);
    const corridorRunsInMiddle: CorridorRun[] = runsOnSide(LaneSide.Middle);
    return {
      corridor,
      corridorRunsBefore: runsInLaneOrder(runsOnSide(LaneSide.Before), CorridorSide.Before),
      corridorRunsInMiddle: [
        ...directRunsInLaneOrder(corridorRunsInMiddle.filter(isDirectRun)),
        ...runsInLaneOrder(corridorRunsInMiddle.filter((corridorRun: CorridorRun): boolean => !isDirectRun(corridorRun)), CorridorSide.Before),
      ],
      corridorRunsAfter: runsInLaneOrder(runsOnSide(LaneSide.After), CorridorSide.After),
    };
  });
}

/**
 * The runs in the order of their lanes, starting from the given side of the corridor. Taken from the shortest to the longest, each gets the lane
 * where it crosses the runs already placed the least; of several such lanes, the furthest from that side.
 */
function runsInLaneOrder(corridorRunsByLength: CorridorRun[], startCorridorSide: CorridorSide): CorridorRun[] {
  return corridorRunsByLength.reduce<CorridorRun[]>((placedCorridorRuns: CorridorRun[], corridorRun: CorridorRun): CorridorRun[] => {
    const crossingCountsByLane: number[] = Array.from({ length: placedCorridorRuns.length + 1 }, (_: undefined, laneIndex: number): number => crossingCountInLane(corridorRun, laneIndex, { placedCorridorRuns, startCorridorSide }));
    const chosenLaneIndex: number = crossingCountsByLane.lastIndexOf(Math.min(...crossingCountsByLane));
    return [...placedCorridorRuns.slice(0, chosenLaneIndex), corridorRun, ...placedCorridorRuns.slice(chosenLaneIndex)];
  }, []);
}

/** How often a run crosses those already placed when it takes the lane at `laneIndex`, moving them one lane on from there. */
function crossingCountInLane(corridorRun: CorridorRun, laneIndex: number, { placedCorridorRuns, startCorridorSide }: { placedCorridorRuns: CorridorRun[]; startCorridorSide: CorridorSide }): number {
  return placedCorridorRuns
    .map((placedCorridorRun: CorridorRun, placedLaneIndex: number): number => {
      const isNearerToStart: boolean = laneIndex <= placedLaneIndex;
      return isNearerToStart === (startCorridorSide === CorridorSide.Before)
        ? crossingCount({ corridorRunInFirstLane: corridorRun, corridorRunInSecondLane: placedCorridorRun })
        : crossingCount({ corridorRunInFirstLane: placedCorridorRun, corridorRunInSecondLane: corridorRun });
    })
    .reduce((totalCount: number, pairCount: number): number => totalCount + pairCount, 0);
}

/** How many lanes each corridor needs room for. */
export function countLanes(allCorridorLanes: CorridorLanes[]): CorridorLaneCounts {
  const corridorLaneCounts: CorridorLaneCounts = { uprightCorridors: [], levelCorridors: [] };
  for (const { corridor, corridorRunsBefore, corridorRunsInMiddle, corridorRunsAfter } of allCorridorLanes) {
    const laneCountsInDirection: number[] = corridor.direction === TrackDirection.Upright ? corridorLaneCounts.uprightCorridors : corridorLaneCounts.levelCorridors;
    laneCountsInDirection[corridor.corridorNumber] = corridorRunsBefore.length + corridorRunsInMiddle.length + corridorRunsAfter.length;
  }
  return corridorLaneCounts;
}

/** Where the lane of each run lies: the x of its centre line in an upright corridor, its y in a level one. */
export function lanePositions(allCorridorLanes: CorridorLanes[], zoneGrid: ZoneGrid): Map<CorridorRun, number> {
  return new Map(allCorridorLanes.flatMap((corridorLanes: CorridorLanes): [CorridorRun, number][] => lanePositionsInCorridor(corridorLanes, zoneGrid)));
}

/** The lanes on a side start close to its factories; those in the middle lie halfway between the two sides. */
function lanePositionsInCorridor({ corridor, corridorRunsBefore, corridorRunsInMiddle, corridorRunsAfter }: CorridorLanes, zoneGrid: ZoneGrid): [CorridorRun, number][] {
  const zoneSpans: ZoneSpan[] = spansAlong(corridor.direction, zoneGrid);
  const zoneSpanBefore: ZoneSpan | undefined = zoneSpans[corridor.corridorNumber - 1];
  const zoneSpanAfter: ZoneSpan | undefined = zoneSpans[corridor.corridorNumber];
  // The lane next to the last one of a side; a corridor at the edge of the floor has a zone, and so lanes, on one side only.
  const firstPositionBefore: number = zoneSpanBefore ? zoneSpanBefore.endPosition + TRACK_CLEARANCE : -Infinity;
  const firstPositionAfter: number = zoneSpanAfter ? zoneSpanAfter.startPosition - TRACK_CLEARANCE : Infinity;
  const firstPositionInMiddle: number = firstMiddleLanePosition({
    positionNextToRunsBefore: firstPositionBefore + corridorRunsBefore.length * TRACK_PITCH,
    positionNextToRunsAfter: firstPositionAfter - corridorRunsAfter.length * TRACK_PITCH,
    middleLanesWidth: (corridorRunsInMiddle.length - 1) * TRACK_PITCH,
  });
  return [
    ...corridorRunsBefore.map((corridorRun: CorridorRun, laneIndex: number): [CorridorRun, number] => [corridorRun, firstPositionBefore + laneIndex * TRACK_PITCH]),
    ...corridorRunsInMiddle.map((corridorRun: CorridorRun, laneIndex: number): [CorridorRun, number] => [corridorRun, firstPositionInMiddle + laneIndex * TRACK_PITCH]),
    ...corridorRunsAfter.map((corridorRun: CorridorRun, laneIndex: number): [CorridorRun, number] => [corridorRun, firstPositionAfter - laneIndex * TRACK_PITCH]),
  ];
}

/** At the edge of the floor the middle lanes come right after those of the only side. */
function firstMiddleLanePosition({ positionNextToRunsBefore, positionNextToRunsAfter, middleLanesWidth }: {
  positionNextToRunsBefore: number;
  positionNextToRunsAfter: number;
  /** From the centre line of the first middle lane to that of the last. */
  middleLanesWidth: number;
}): number {
  if (positionNextToRunsBefore === -Infinity) {
    return positionNextToRunsAfter - middleLanesWidth;
  }
  if (positionNextToRunsAfter === Infinity) {
    return positionNextToRunsBefore;
  }
  return (positionNextToRunsBefore + positionNextToRunsAfter - middleLanesWidth) / 2;
}
