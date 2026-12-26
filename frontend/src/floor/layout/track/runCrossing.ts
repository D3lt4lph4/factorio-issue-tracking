// How often two tracks cross where they run beside each other in one corridor, told from the two ends of each run.
import { type CorridorRun, runLength, type RunEnd } from "./corridor";
import { CorridorSide } from "./CorridorSide";

/** Two runs of one corridor, by the order of their lanes from the side before the corridor. */
export interface NeighbouringRuns {
  corridorRunInFirstLane: CorridorRun;
  corridorRunInSecondLane: CorridorRun;
}

/** A run crosses the lane of the other one where it turns to that side, unless the other run does not reach that far along the corridor. */
export function crossingCount({ corridorRunInFirstLane, corridorRunInSecondLane }: NeighbouringRuns): number {
  return turnCountInto(corridorRunInSecondLane, CorridorSide.After, corridorRunInFirstLane) + turnCountInto(corridorRunInFirstLane, CorridorSide.Before, corridorRunInSecondLane);
}

/** How many ends of `turningCorridorRun` turn to the given side at a place `crossedCorridorRun` passes. */
function turnCountInto(crossedCorridorRun: CorridorRun, corridorSide: CorridorSide, turningCorridorRun: CorridorRun): number {
  return turningCorridorRun.runEnds.filter(({ positionAlongCorridor, corridorSideTurnedTo }: RunEnd): boolean => corridorSideTurnedTo === corridorSide && passesAt(positionAlongCorridor, crossedCorridorRun)).length;
}

function passesAt(positionAlongCorridor: number, corridorRun: CorridorRun): boolean {
  return corridorRun.runEnds.every((runEnd: RunEnd): boolean => {
    const distanceToEnd: number = Math.abs(runEnd.positionAlongCorridor - positionAlongCorridor);
    return distanceToEnd > 0 && distanceToEnd < runLength(corridorRun);
  });
}
