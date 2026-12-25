// The lanes of the corridors: which one each run of each track has, and where it lies. No two runs share a lane.
import { TRACK_CLEARANCE, TRACK_PITCH } from "../floorMeasures";
import type { CorridorLaneCounts, ZoneGrid } from "../zone/zoneGrid";
import { type Corridor, type CorridorRun, isSameCorridor, spansAlong } from "./corridor";
import { directRunsInLaneOrder, isDirectRun } from "./directRun";
import type { TrackRoute } from "./trackRoute";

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
 * The lanes of every corridor a track runs in. On each side the shortest runs are nearest to the factories, so that a longer one passes around them
 * instead of across. In the middle come the direct runs, in the order that keeps their rails apart, then the others.
 */
export function assignLanes(trackRoutes: TrackRoute[]): CorridorLanes[] {
  const corridorRuns = trackRoutes.flatMap(({ corridorRunsOut, corridorRunsBack }) => [...corridorRunsOut, ...corridorRunsBack]);
  const corridors = corridorRuns
    .map(({ corridor }) => corridor)
    .filter((corridor, position, allCorridors) => allCorridors.findIndex((otherCorridor) => isSameCorridor(corridor, otherCorridor)) === position);
  return corridors.map((corridor) => {
    const corridorRunsByLength = corridorRuns.filter((corridorRun) => isSameCorridor(corridorRun.corridor, corridor)).sort((run, otherRun) => run.runLength - otherRun.runLength);
    const runsOnSide = (laneSide: CorridorRun["laneSide"]) => corridorRunsByLength.filter((corridorRun) => corridorRun.laneSide === laneSide);
    const corridorRunsInMiddle = runsOnSide("middle");
    return {
      corridor,
      corridorRunsBefore: runsOnSide("before"),
      corridorRunsInMiddle: [
        ...directRunsInLaneOrder(corridorRunsInMiddle.filter(isDirectRun)),
        ...corridorRunsInMiddle.filter((corridorRun) => !isDirectRun(corridorRun)),
      ],
      corridorRunsAfter: runsOnSide("after"),
    };
  });
}

/** How many lanes each corridor needs room for. */
export function countLanes(allCorridorLanes: CorridorLanes[]): CorridorLaneCounts {
  const corridorLaneCounts: CorridorLaneCounts = { uprightCorridors: [], levelCorridors: [] };
  for (const { corridor, corridorRunsBefore, corridorRunsInMiddle, corridorRunsAfter } of allCorridorLanes) {
    const laneCountsInDirection = corridor.direction === "upright" ? corridorLaneCounts.uprightCorridors : corridorLaneCounts.levelCorridors;
    laneCountsInDirection[corridor.corridorNumber] = corridorRunsBefore.length + corridorRunsInMiddle.length + corridorRunsAfter.length;
  }
  return corridorLaneCounts;
}

/** Where the lane of each run lies: the x of its centre line in an upright corridor, its y in a level one. */
export function lanePositions(allCorridorLanes: CorridorLanes[], zoneGrid: ZoneGrid): Map<CorridorRun, number> {
  return new Map(allCorridorLanes.flatMap((corridorLanes) => lanePositionsInCorridor(corridorLanes, zoneGrid)));
}

/** The lanes on a side start close to its factories; those in the middle lie halfway between the two sides. */
function lanePositionsInCorridor({ corridor, corridorRunsBefore, corridorRunsInMiddle, corridorRunsAfter }: CorridorLanes, zoneGrid: ZoneGrid): [CorridorRun, number][] {
  const zoneSpans = spansAlong(corridor.direction, zoneGrid);
  const zoneSpanBefore = zoneSpans[corridor.corridorNumber - 1];
  const zoneSpanAfter = zoneSpans[corridor.corridorNumber];
  // The lane next to the last one of a side; a corridor at the edge of the floor has a zone, and so lanes, on one side only.
  const firstPositionBefore = zoneSpanBefore ? zoneSpanBefore.endPosition + TRACK_CLEARANCE : -Infinity;
  const firstPositionAfter = zoneSpanAfter ? zoneSpanAfter.startPosition - TRACK_CLEARANCE : Infinity;
  const firstPositionInMiddle = firstMiddleLanePosition({
    positionNextToRunsBefore: firstPositionBefore + corridorRunsBefore.length * TRACK_PITCH,
    positionNextToRunsAfter: firstPositionAfter - corridorRunsAfter.length * TRACK_PITCH,
    middleLanesWidth: (corridorRunsInMiddle.length - 1) * TRACK_PITCH,
  });
  return [
    ...corridorRunsBefore.map((corridorRun, laneIndex): [CorridorRun, number] => [corridorRun, firstPositionBefore + laneIndex * TRACK_PITCH]),
    ...corridorRunsInMiddle.map((corridorRun, laneIndex): [CorridorRun, number] => [corridorRun, firstPositionInMiddle + laneIndex * TRACK_PITCH]),
    ...corridorRunsAfter.map((corridorRun, laneIndex): [CorridorRun, number] => [corridorRun, firstPositionAfter - laneIndex * TRACK_PITCH]),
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
