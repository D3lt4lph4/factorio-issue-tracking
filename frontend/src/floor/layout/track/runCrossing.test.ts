import { describe, expect, it } from "vitest";
import type { CorridorRun } from "./corridor";
import { crossingCount } from "./runCrossing";

const corridor = { direction: "upright", corridorNumber: 1 } as const;

interface RunToMake {
  startPosition: number;
  endPosition: number;
}

/** Both of its ends turn to the side before the corridor. */
function runTurningBefore({ startPosition, endPosition }: RunToMake): CorridorRun {
  return {
    corridor,
    laneSide: "before",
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
