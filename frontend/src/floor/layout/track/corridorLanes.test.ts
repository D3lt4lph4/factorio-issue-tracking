import { describe, expect, it } from "vitest";
import { TRACK_CLEARANCE, TRACK_PITCH } from "../floorMeasures";
import { zoneNamed } from "../fixtures/factoriesInZones";
import { layZoneGrid } from "../zone/zoneGrid";
import type { CorridorRun, CorridorSide } from "./corridor";
import { assignLanes, countLanes, lanePositions } from "./corridorLanes";
import type { TrackRoute } from "./trackRoute";

const corridor = { direction: "upright", corridorNumber: 1 } as const;

function corridorRun(laneSide: CorridorSide | "middle", runLength: number): CorridorRun {
  return { corridor, laneSide, runLength };
}

/** The lanes of runs that all belong to one track; which track a run belongs to changes nothing. */
function lanesOf(corridorRuns: CorridorRun[]) {
  const trackRoute: Pick<TrackRoute, "corridorRunsOut" | "corridorRunsBack"> = { corridorRunsOut: corridorRuns, corridorRunsBack: [] };
  return assignLanes({ trackRoutes: [trackRoute as TrackRoute], directRuns: [] });
}

const longCorridorRun = corridorRun("before", 90);
const shortCorridorRun = corridorRun("before", 20);
const corridorRunAfter = corridorRun("after", 50);
const corridorRunInMiddle = corridorRun("middle", 70);
const allCorridorLanes = lanesOf([longCorridorRun, corridorRunAfter, shortCorridorRun, corridorRunInMiddle]);

describe("assignLanes", () => {
  it("puts the shortest run of a side nearest to its factories", () => {
    expect(allCorridorLanes[0]!.corridorRunsBefore).toEqual([shortCorridorRun, longCorridorRun]);
  });
});

describe("countLanes", () => {
  it("counts one lane per run of the corridor", () => {
    expect(countLanes(allCorridorLanes).uprightCorridors[1]).toBe(4);
  });
});

describe("lanePositions", () => {
  const size = { width: 40, height: 20 };
  const zoneGrid = layZoneGrid([{ zone: zoneNamed("A1"), size }, { zone: zoneNamed("B1"), size }], countLanes(allCorridorLanes));
  const positionOfRun = lanePositions(allCorridorLanes, zoneGrid);
  const [zoneSpanBefore, zoneSpanAfter] = zoneGrid.columnZoneSpans;

  it("starts the lanes of each side at the clearance from its factories", () => {
    expect(positionOfRun.get(shortCorridorRun)).toBe(zoneSpanBefore!.endPosition + TRACK_CLEARANCE);
    expect(positionOfRun.get(corridorRunAfter)).toBe(zoneSpanAfter!.startPosition - TRACK_CLEARANCE);
  });

  it("lays the lanes of a side one track beside the other", () => {
    expect(positionOfRun.get(longCorridorRun)! - positionOfRun.get(shortCorridorRun)!).toBe(TRACK_PITCH);
  });

  it("lays the middle lane halfway between the lanes of the two sides", () => {
    const distanceFromBefore = positionOfRun.get(corridorRunInMiddle)! - positionOfRun.get(longCorridorRun)!;
    expect(positionOfRun.get(corridorRunAfter)! - positionOfRun.get(corridorRunInMiddle)!).toBe(distanceFromBefore);
  });
});
