import { describe, expect, it } from "vitest";
import { TRACK_PITCH } from "../floorMeasures";
import { type DirectRun, directRunBetween, withDirectRun } from "./directRun";
import type { Gate } from "./gate";

const corridor = { direction: "upright", corridorNumber: 1 } as const;
const gateBefore = (positionAlongCorridor: number): Gate => ({ corridor, corridorSide: "before", positionAlongCorridor });
const gateAfter = (positionAlongCorridor: number): Gate => ({ corridor, corridorSide: "after", positionAlongCorridor });
const directRun = ({ positionBefore, positionAfter }: { positionBefore: number; positionAfter: number }): DirectRun => directRunBetween(gateBefore(positionBefore), gateAfter(positionAfter))!;

describe("directRunBetween", () => {
  it("is the same whichever gate the track leaves first", () => {
    expect(directRunBetween(gateAfter(30), gateBefore(10))).toEqual(directRunBetween(gateBefore(10), gateAfter(30)));
  });

  it("joins two gates exactly face to face", () => {
    expect(directRunBetween(gateBefore(10), gateAfter(10))!.runLength).toBe(0);
  });

  it("does not join two gates too little apart for a track to turn twice", () => {
    expect(directRunBetween(gateBefore(10), gateAfter(10 + TRACK_PITCH - 1))).toBeNull();
  });
});

describe("withDirectRun", () => {
  it("puts first the run that comes in level with the way out of the other", () => {
    const directRunLeavingAtForty = directRun({ positionBefore: 10, positionAfter: 40 });
    const directRunEnteringAtForty = directRun({ positionBefore: 40, positionAfter: 80 });
    expect(withDirectRun([directRunLeavingAtForty], directRunEnteringAtForty)).toEqual([directRunEnteringAtForty, directRunLeavingAtForty]);
    expect(withDirectRun([directRunEnteringAtForty], directRunLeavingAtForty)).toEqual([directRunEnteringAtForty, directRunLeavingAtForty]);
  });

  it("refuses a run when each of the two would have to come first", () => {
    expect(withDirectRun([directRun({ positionBefore: 10, positionAfter: 40 })], directRun({ positionBefore: 40, positionAfter: 10 }))).toBeNull();
  });
});
