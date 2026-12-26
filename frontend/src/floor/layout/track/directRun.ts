// The runs that cross a corridor from a factory on one side to a factory on the other, and the order their lanes must have.
import { TRACK_PITCH } from "../floorMeasures";
import type { CorridorRun, RunEnd } from "./corridor";
import { CorridorSide } from "./CorridorSide";
import type { Gate } from "./gate";
import { LaneSide } from "./LaneSide";

/** It comes in level with one gate, follows its lane, and goes out level with the other gate (level or upright, as the corridor has it). */
export interface DirectRun extends CorridorRun {
  laneSide: typeof LaneSide.Middle;
  /** Of the gate on the side before the corridor, and of the one after it, along the corridor. */
  gatePositionBefore: number;
  gatePositionAfter: number;
}

export function isDirectRun(corridorRun: CorridorRun): corridorRun is DirectRun {
  return "gatePositionBefore" in corridorRun;
}

/** Null when the two gates are too little apart for a track to turn twice between them, and not exactly face to face. */
export function directRunBetween(gate: Gate, otherGate: Gate): DirectRun | null {
  const [gateBefore, gateAfter]: [Gate, Gate] = gate.corridorSide === CorridorSide.Before ? [gate, otherGate] : [otherGate, gate];
  const distanceBetweenGates: number = Math.abs(gateBefore.positionAlongCorridor - gateAfter.positionAlongCorridor);
  if (distanceBetweenGates > 0 && distanceBetweenGates < TRACK_PITCH) {
    return null;
  }
  return {
    corridor: gate.corridor,
    laneSide: LaneSide.Middle,
    runEnds: [endAtGate(gateBefore), endAtGate(gateAfter)],
    gatePositionBefore: gateBefore.positionAlongCorridor,
    gatePositionAfter: gateAfter.positionAlongCorridor,
  };
}

/** A track turns out of a corridor into a gate on the side the factory of the gate stands on. */
export function endAtGate({ positionAlongCorridor, corridorSide }: Gate): RunEnd {
  return { positionAlongCorridor, corridorSideTurnedTo: corridorSide };
}

/**
 * The direct runs of one corridor in the order of their lanes, from the side before the corridor, that keeps their rails apart.
 * No run has to come both after one and before another, because each factory is linked to the closest one not reached yet: so the runs that must
 * come before another one simply go first.
 */
export function directRunsInLaneOrder(directRuns: DirectRun[]): DirectRun[] {
  const comesBeforeAnother = (directRun: DirectRun): boolean => directRuns.some((otherDirectRun: DirectRun): boolean => otherDirectRun !== directRun && mustComeFirst(directRun, otherDirectRun));
  return [...directRuns.filter(comesBeforeAnother), ...directRuns.filter((directRun: DirectRun): boolean => !comesBeforeAnother(directRun))];
}

/** Where a run comes in at the height another one goes out, it must reach its lane before the other leaves its own, or they share rails. */
function mustComeFirst(directRun: DirectRun, otherDirectRun: DirectRun): boolean {
  return Math.abs(directRun.gatePositionBefore - otherDirectRun.gatePositionAfter) < TRACK_PITCH;
}
