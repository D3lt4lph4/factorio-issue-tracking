import { describe, expect, it } from "vitest";
import type { CorridorRun } from "./corridor";
import { crossingCount, fewestCrossings } from "./runCrossing";

const corridor = { direction: "upright", corridorNumber: 1 } as const;

interface RunToMake {
  startPosition: number;
  endPosition: number;
  laneSide?: CorridorRun["laneSide"];
}

/** Both of its ends turn to the side before the corridor. */
function runTurningBefore({ startPosition, endPosition, laneSide = "before" }: RunToMake): CorridorRun {
  return {
    corridor,
    laneSide,
    runEnds: [
      { positionAlongCorridor: startPosition, corridorSideTurnedTo: "before" },
      { positionAlongCorridor: endPosition, corridorSideTurnedTo: "before" },
    ],
  };
}

const longCorridorRun = runTurningBefore({ startPosition: 0, endPosition: 90 });
const shortCorridorRun = runTurningBefore({ startPosition: 20, endPosition: 40 });

describe("crossingCount", () => {
  it("counts each end of a run that turns across the lane of the other", () => {
    expect(crossingCount({ corridorRunInFirstLane: longCorridorRun, corridorRunInSecondLane: shortCorridorRun })).toBe(2);
  });

  it("counts nothing where a run turns beyond the ends of the other", () => {
    expect(crossingCount({ corridorRunInFirstLane: shortCorridorRun, corridorRunInSecondLane: longCorridorRun })).toBe(0);
  });
});

describe("fewestCrossings", () => {
  it("takes the better order of two runs on the same side", () => {
    expect(fewestCrossings(longCorridorRun, shortCorridorRun)).toBe(0);
  });

  it("keeps the only order of two runs on different sides", () => {
    const shortCorridorRunInMiddle = runTurningBefore({ startPosition: 20, endPosition: 40, laneSide: "middle" });
    expect(fewestCrossings(longCorridorRun, shortCorridorRunInMiddle)).toBe(2);
    expect(fewestCrossings(shortCorridorRunInMiddle, longCorridorRun)).toBe(2);
  });
});
