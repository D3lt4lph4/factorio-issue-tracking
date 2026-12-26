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

const longCorridorRun: CorridorRun = corridorRun(LaneSide.Before, 90);
const shortCorridorRun: CorridorRun = corridorRun(LaneSide.Before, 20);
const corridorRunAfter: CorridorRun = corridorRun(LaneSide.After, 50);
const corridorRunInMiddle: CorridorRun = corridorRun(LaneSide.Middle, 70);
const allCorridorLanes: CorridorLanes[] = lanesOf([longCorridorRun, corridorRunAfter, shortCorridorRun, corridorRunInMiddle]);

describe("assignLanes", () => {
  it("puts the shortest run of a side nearest to its factories when all turn back to them", () => {
    expect(allCorridorLanes[0]!.corridorRunsBefore).toEqual([shortCorridorRun, longCorridorRun]);
  });

  it("puts a short run that turns away from its factories outside a longer one", () => {
    const shortCorridorRunTurningAway: CorridorRun = corridorRun(LaneSide.Before, 20, CorridorSide.After);
    expect(lanesOf([shortCorridorRunTurningAway, longCorridorRun])[0]!.corridorRunsBefore).toEqual([longCorridorRun, shortCorridorRunTurningAway]);
  });

  it("orders the lanes of the other side of the corridor alike, from its own factories", () => {
    const longCorridorRunAfter: CorridorRun = corridorRun(LaneSide.After, 90);
    const shortCorridorRunTurningAway: CorridorRun = corridorRun(LaneSide.After, 20, CorridorSide.Before);
    expect(lanesOf([shortCorridorRunTurningAway, longCorridorRunAfter])[0]!.corridorRunsAfter).toEqual([longCorridorRunAfter, shortCorridorRunTurningAway]);
  });
});

describe("countLanes", () => {
  it("counts one lane per run of the corridor", () => {
    expect(countLanes(allCorridorLanes).uprightCorridors[1]).toBe(4);
  });
});

describe("lanePositions", () => {
  const size: Size = { width: 40, height: 20 };
  const zoneGrid: ZoneGrid = layZoneGrid([{ zone: zoneNamed("A1"), size }, { zone: zoneNamed("B1"), size }], countLanes(allCorridorLanes));
  const positionOfRun: Map<CorridorRun, number> = lanePositions(allCorridorLanes, zoneGrid);
  const [zoneSpanBefore, zoneSpanAfter]: ZoneSpan[] = zoneGrid.columnZoneSpans;

  it("starts the lanes of each side at the clearance from its factories", () => {
    expect(positionOfRun.get(shortCorridorRun)).toBe(zoneSpanBefore!.endPosition + TRACK_CLEARANCE);
    expect(positionOfRun.get(corridorRunAfter)).toBe(zoneSpanAfter!.startPosition - TRACK_CLEARANCE);
  });

  it("lays the lanes of a side one track beside the other", () => {
    expect(positionOfRun.get(longCorridorRun)! - positionOfRun.get(shortCorridorRun)!).toBe(TRACK_PITCH);
  });

  it("lays the middle lane halfway between the lanes of the two sides", () => {
    const distanceFromBefore: number = positionOfRun.get(corridorRunInMiddle)! - positionOfRun.get(longCorridorRun)!;
    expect(positionOfRun.get(corridorRunAfter)! - positionOfRun.get(corridorRunInMiddle)!).toBe(distanceFromBefore);
  });
});
