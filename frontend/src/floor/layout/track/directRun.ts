// The runs that cross a corridor from a factory on one side to a factory on the other, and the order their lanes must have.
import { TRACK_PITCH } from "../floorMeasures";
import { type CorridorRun, isSameCorridor } from "./corridor";
import type { Gate } from "./gate";

/** It comes in level with one gate, follows its lane, and goes out level with the other gate (level or upright, as the corridor has it). */
export interface DirectRun extends CorridorRun {
  laneSide: "middle";
  /** Of the gate on the side before the corridor, and of the one after it, along the corridor. */
  gatePositionBefore: number;
  gatePositionAfter: number;
}

export function isDirectRun(corridorRun: CorridorRun): corridorRun is DirectRun {
  return "gatePositionBefore" in corridorRun;
}

/** Null when the two gates are too little apart for a track to turn twice between them, and not exactly face to face. */
export function directRunBetween(gate: Gate, otherGate: Gate): DirectRun | null {
  const [gateBefore, gateAfter] = gate.corridorSide === "before" ? [gate, otherGate] : [otherGate, gate];
  const runLength = Math.abs(gateBefore.positionAlongCorridor - gateAfter.positionAlongCorridor);
  if (runLength > 0 && runLength < TRACK_PITCH) {
    return null;
  }
  return {
    corridor: gate.corridor,
    laneSide: "middle",
    runLength,
    gatePositionBefore: gateBefore.positionAlongCorridor,
    gatePositionAfter: gateAfter.positionAlongCorridor,
  };
}

/**
 * The direct runs of the floor with one more. Those of one corridor are in the order of their lanes, from the side before the corridor, that keeps
 * their rails apart.
 * Null when no such order exists: the added track must then go around.
 */
export function withDirectRun(directRunsInLaneOrder: DirectRun[], addedDirectRun: DirectRun): DirectRun[] | null {
  const positionAfterLastLeader = directRunsInLaneOrder.reduce(
    (positionAfterLeader, directRun, position) => (mustComeFirst(directRun, addedDirectRun) ? position + 1 : positionAfterLeader),
    0,
  );
  const directRunsUpToLastLeader = directRunsInLaneOrder.slice(0, positionAfterLastLeader);
  if (directRunsUpToLastLeader.some((directRun) => mustComeFirst(addedDirectRun, directRun))) {
    return null;
  }
  return [...directRunsUpToLastLeader, addedDirectRun, ...directRunsInLaneOrder.slice(positionAfterLastLeader)];
}

/** Where a run comes in at the height another one goes out, it must reach its lane before the other leaves its own, or they share rails. */
function mustComeFirst(directRun: DirectRun, otherDirectRun: DirectRun): boolean {
  return isSameCorridor(directRun.corridor, otherDirectRun.corridor) && Math.abs(directRun.gatePositionBefore - otherDirectRun.gatePositionAfter) < TRACK_PITCH;
}
