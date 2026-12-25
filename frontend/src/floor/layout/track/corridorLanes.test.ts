import { describe, expect, it } from "vitest";
import { TRACK_CLEARANCE, TRACK_PITCH } from "../floorMeasures";
import { zoneNamed } from "../fixtures/factoriesInZones";
import { layZoneGrid } from "../zone/zoneGrid";
import type { CorridorRun, CorridorSide } from "./corridor";
import { assignLanes, countLanes, lanePositions } from "./corridorLanes";
import type { TrackRoute } from "./trackRoute";

const corridor = { direction: "upright", corridorNumber: 1 } as const;

/** It starts at 0 along the corridor, turned to the side of its lane, and ends turned to the same side unless another is given. */
function corridorRun(laneSide: CorridorSide | "middle", endPosition: number, endCorridorSide: CorridorSide = laneSide === "after" ? "after" : "before"): CorridorRun {
  return {
    corridor,
    laneSide,
    runEnds: [
      { positionAlongCorridor: 0, corridorSideTurnedTo: laneSide === "after" ? "after" : "before" },
      { positionAlongCorridor: endPosition, corridorSideTurnedTo: endCorridorSide },
    ],
  };
}

/** The lanes of runs that all belong to one track; which track a run belongs to changes nothing. */
function lanesOf(corridorRuns: CorridorRun[]) {
  const trackRoute: Pick<TrackRoute, "corridorRunsOut" | "corridorRunsBack"> = { corridorRunsOut: corridorRuns, corridorRunsBack: [] };
  return assignLanes([trackRoute as TrackRoute]);
}

const longCorridorRun = corridorRun("before", 90);
const shortCorridorRun = corridorRun("before", 20);
const corridorRunAfter = corridorRun("after", 50);
const corridorRunInMiddle = corridorRun("middle", 70);
const allCorridorLanes = lanesOf([longCorridorRun, corridorRunAfter, shortCorridorRun, corridorRunInMiddle]);

describe("assignLanes", () => {
  it("puts the shortest run of a side nearest to its factories when all turn back to them", () => {
    expect(allCorridorLanes[0]!.corridorRunsBefore).toEqual([shortCorridorRun, longCorridorRun]);
  });

  it("puts a short run that turns away from its factories outside a longer one", () => {
    const shortCorridorRunTurningAway = corridorRun("before", 20, "after");
    expect(lanesOf([shortCorridorRunTurningAway, longCorridorRun])[0]!.corridorRunsBefore).toEqual([longCorridorRun, shortCorridorRunTurningAway]);
  });

  it("orders the lanes of the other side of the corridor alike, from its own factories", () => {
    const longCorridorRunAfter = corridorRun("after", 90);
    const shortCorridorRunTurningAway = corridorRun("after", 20, "before");
    expect(lanesOf([shortCorridorRunTurningAway, longCorridorRunAfter])[0]!.corridorRunsAfter).toEqual([longCorridorRunAfter, shortCorridorRunTurningAway]);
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
