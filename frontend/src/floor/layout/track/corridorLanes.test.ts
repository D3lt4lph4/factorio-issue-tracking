import { describe, expect, it } from "vitest";
import { TRACK_CLEARANCE, TRACK_PITCH } from "../floorMeasures";
import { zoneNamed } from "../fixtures/factoriesInZones";
import type { Size } from "../geometry";
import { type ZoneGrid, type ZoneSpan, layZoneGrid } from "../zone/zoneGrid";
import type { Corridor, CorridorRun } from "./corridor";
import { type CorridorLanes, assignLanes, countLanes, lanePositions } from "./corridorLanes";
import { CorridorSide } from "./CorridorSide";
import { LaneSide } from "./LaneSide";
import { TrackDirection } from "./TrackDirection";
import type { TrackRoute } from "./trackRoute";

const corridor: Corridor = { direction: TrackDirection.Upright, corridorNumber: 1 };

/** It starts at 0 along the corridor, turned to the side of its lane, and ends turned to the same side unless another is given. */
function corridorRun(laneSide: LaneSide, endPosition: number, endCorridorSide: CorridorSide = laneSide === LaneSide.After ? CorridorSide.After : CorridorSide.Before): CorridorRun {
  return {
    corridor,
    laneSide,
    runEnds: [
      { positionAlongCorridor: 0, corridorSideTurnedTo: laneSide === LaneSide.After ? CorridorSide.After : CorridorSide.Before },
      { positionAlongCorridor: endPosition, corridorSideTurnedTo: endCorridorSide },
    ],
  };
}

/** The lanes of runs that all belong to one track; which track a run belongs to changes nothing. */
function lanesOf(corridorRuns: CorridorRun[]): CorridorLanes[] {
  const trackRoute: Pick<TrackRoute, "corridorRunsOut" | "corridorRunsBack"> = { corridorRunsOut: corridorRuns, corridorRunsBack: [] };
  return assignLanes([trackRoute as TrackRoute]);
}

const LONG_RUN_END_POSITION: number = 90;
const SHORT_RUN_END_POSITION: number = 20;
const RUN_END_POSITION_AFTER: number = 50;
const RUN_END_POSITION_IN_MIDDLE: number = 70;

const longCorridorRun: CorridorRun = corridorRun(LaneSide.Before, LONG_RUN_END_POSITION);
const shortCorridorRun: CorridorRun = corridorRun(LaneSide.Before, SHORT_RUN_END_POSITION);
const corridorRunAfter: CorridorRun = corridorRun(LaneSide.After, RUN_END_POSITION_AFTER);
const corridorRunInMiddle: CorridorRun = corridorRun(LaneSide.Middle, RUN_END_POSITION_IN_MIDDLE);
const allCorridorRuns: CorridorRun[] = [longCorridorRun, corridorRunAfter, shortCorridorRun, corridorRunInMiddle];
const allCorridorLanes: CorridorLanes[] = lanesOf(allCorridorRuns);

describe("assignLanes", (): void => {
  it("puts the shortest run of a side nearest to its factories when all turn back to them", (): void => {
    expect(allCorridorLanes[0]!.corridorRunsBefore).toEqual([shortCorridorRun, longCorridorRun]);
  });

  it("puts a short run that turns away from its factories outside a longer one", (): void => {
    const shortCorridorRunTurningAway: CorridorRun = corridorRun(LaneSide.Before, SHORT_RUN_END_POSITION, CorridorSide.After);
    expect(lanesOf([shortCorridorRunTurningAway, longCorridorRun])[0]!.corridorRunsBefore).toEqual([longCorridorRun, shortCorridorRunTurningAway]);
  });

  it("orders the lanes of the other side of the corridor alike, from its own factories", (): void => {
    const longCorridorRunAfter: CorridorRun = corridorRun(LaneSide.After, LONG_RUN_END_POSITION);
    const shortCorridorRunTurningAway: CorridorRun = corridorRun(LaneSide.After, SHORT_RUN_END_POSITION, CorridorSide.Before);
    expect(lanesOf([shortCorridorRunTurningAway, longCorridorRunAfter])[0]!.corridorRunsAfter).toEqual([longCorridorRunAfter, shortCorridorRunTurningAway]);
  });
});

describe("countLanes", (): void => {
  it("counts one lane per run of the corridor", (): void => {
    expect(countLanes(allCorridorLanes).uprightCorridors[corridor.corridorNumber]).toBe(allCorridorRuns.length);
  });
});

describe("lanePositions", (): void => {
  const factorySize: Size = { width: 40, height: 20 };
  const zoneGrid: ZoneGrid = layZoneGrid([{ zone: zoneNamed("A1"), size: factorySize }, { zone: zoneNamed("B1"), size: factorySize }], countLanes(allCorridorLanes));
  const positionOfRun: Map<CorridorRun, number> = lanePositions(allCorridorLanes, zoneGrid);
  const [zoneSpanBefore, zoneSpanAfter]: ZoneSpan[] = zoneGrid.columnZoneSpans;

  it("starts the lanes of each side at the clearance from its factories", (): void => {
    expect(positionOfRun.get(shortCorridorRun)).toBe(zoneSpanBefore!.endPosition + TRACK_CLEARANCE);
    expect(positionOfRun.get(corridorRunAfter)).toBe(zoneSpanAfter!.startPosition - TRACK_CLEARANCE);
  });

  it("lays the lanes of a side one track beside the other", (): void => {
    expect(positionOfRun.get(longCorridorRun)! - positionOfRun.get(shortCorridorRun)!).toBe(TRACK_PITCH);
  });

  it("lays the middle lane halfway between the lanes of the two sides", (): void => {
    const distanceFromBefore: number = positionOfRun.get(corridorRunInMiddle)! - positionOfRun.get(longCorridorRun)!;
    expect(positionOfRun.get(corridorRunAfter)! - positionOfRun.get(corridorRunInMiddle)!).toBe(distanceFromBefore);
  });
});
