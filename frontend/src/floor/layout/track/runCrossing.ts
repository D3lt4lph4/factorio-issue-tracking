// How often two tracks cross where they run beside each other in one corridor, told from the two ends of each run.
import { type CorridorRun, type CorridorSide, runLength } from "./corridor";

/** Two runs of one corridor, by the order of their lanes from the side before the corridor. */
export interface NeighbouringRuns {
  corridorRunInFirstLane: CorridorRun;
  corridorRunInSecondLane: CorridorRun;
}

/** A run crosses the lane of the other one where it turns to that side, unless the other run does not reach that far along the corridor. */
export function crossingCount({ corridorRunInFirstLane, corridorRunInSecondLane }: NeighbouringRuns): number {
  return turnCountInto(corridorRunInSecondLane, "after", corridorRunInFirstLane) + turnCountInto(corridorRunInFirstLane, "before", corridorRunInSecondLane);
}

/** The crossings left with the better of the two orders of lanes; runs that keep to different sides of the corridor have only one. */
export function fewestCrossings(corridorRun: CorridorRun, otherCorridorRun: CorridorRun): number {
  const crossingCountWhenFirst = crossingCount({ corridorRunInFirstLane: corridorRun, corridorRunInSecondLane: otherCorridorRun });
  const crossingCountWhenSecond = crossingCount({ corridorRunInFirstLane: otherCorridorRun, corridorRunInSecondLane: corridorRun });
  if (corridorRun.laneSide === otherCorridorRun.laneSide) {
    return Math.min(crossingCountWhenFirst, crossingCountWhenSecond);
  }
  const isFirst = corridorRun.laneSide === "before" || otherCorridorRun.laneSide === "after";
  return isFirst ? crossingCountWhenFirst : crossingCountWhenSecond;
}

/** How many ends of `turningCorridorRun` turn to the given side at a place `crossedCorridorRun` passes. */
function turnCountInto(crossedCorridorRun: CorridorRun, corridorSide: CorridorSide, turningCorridorRun: CorridorRun): number {
  return turningCorridorRun.runEnds.filter(({ positionAlongCorridor, corridorSideTurnedTo }) => corridorSideTurnedTo === corridorSide && passesAt(positionAlongCorridor, crossedCorridorRun)).length;
}

function passesAt(positionAlongCorridor: number, corridorRun: CorridorRun): boolean {
  return corridorRun.runEnds.every((runEnd) => {
    const distanceToEnd = Math.abs(runEnd.positionAlongCorridor - positionAlongCorridor);
    return distanceToEnd > 0 && distanceToEnd < runLength(corridorRun);
  });
}
