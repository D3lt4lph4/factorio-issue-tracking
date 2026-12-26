import { describe, expect, it } from "vitest";
import type { Corridor, CorridorRun } from "./corridor";
import { CorridorSide } from "./CorridorSide";
import { LaneSide } from "./LaneSide";
import { crossingCount } from "./runCrossing";
import { TrackDirection } from "./TrackDirection";

const corridor: Corridor = { direction: TrackDirection.Upright, corridorNumber: 1 };

interface RunToMake {
  startPosition: number;
  endPosition: number;
}

/** Both of its ends turn to the side before the corridor. */
function runTurningBefore({ startPosition, endPosition }: RunToMake): CorridorRun {
  return {
    corridor,
    laneSide: LaneSide.Before,
    runEnds: [
      { positionAlongCorridor: startPosition, corridorSideTurnedTo: CorridorSide.Before },
      { positionAlongCorridor: endPosition, corridorSideTurnedTo: CorridorSide.Before },
    ],
  };
}

const longCorridorRun: CorridorRun = runTurningBefore({ startPosition: 0, endPosition: 90 });
const shortCorridorRun: CorridorRun = runTurningBefore({ startPosition: 20, endPosition: 40 });

describe("crossingCount", (): void => {
  it("counts each end of a run that turns across the lane of the other", (): void => {
    expect(crossingCount({ corridorRunInFirstLane: longCorridorRun, corridorRunInSecondLane: shortCorridorRun })).toBe(2);
  });

  it("counts nothing where a run turns beyond the ends of the other", (): void => {
    expect(crossingCount({ corridorRunInFirstLane: shortCorridorRun, corridorRunInSecondLane: longCorridorRun })).toBe(0);
  });
});
