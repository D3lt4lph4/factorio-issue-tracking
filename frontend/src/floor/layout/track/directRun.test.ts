import { describe, expect, it } from "vitest";
import { TRACK_PITCH } from "../floorMeasures";
import { type Corridor, runLength } from "./corridor";
import { CorridorSide } from "./CorridorSide";
import { type DirectRun, directRunBetween, directRunsInLaneOrder } from "./directRun";
import type { Gate } from "./gate";
import { TrackDirection } from "./TrackDirection";

const corridor: Corridor = { direction: TrackDirection.Upright, corridorNumber: 1 };
const gateBefore = (positionAlongCorridor: number): Gate => ({ corridor, corridorSide: CorridorSide.Before, positionAlongCorridor });
const gateAfter = (positionAlongCorridor: number): Gate => ({ corridor, corridorSide: CorridorSide.After, positionAlongCorridor });
const directRun = ({ positionBefore, positionAfter }: { positionBefore: number; positionAfter: number }): DirectRun => directRunBetween(gateBefore(positionBefore), gateAfter(positionAfter))!;

describe("directRunBetween", () => {
  it("is the same whichever gate the track leaves first", () => {
    expect(directRunBetween(gateAfter(30), gateBefore(10))).toEqual(directRunBetween(gateBefore(10), gateAfter(30)));
  });

  it("joins two gates exactly face to face", () => {
    expect(runLength(directRunBetween(gateBefore(10), gateAfter(10))!)).toBe(0);
  });

  it("does not join two gates too little apart for a track to turn twice", () => {
    expect(directRunBetween(gateBefore(10), gateAfter(10 + TRACK_PITCH - 1))).toBeNull();
  });
});

describe("directRunsInLaneOrder", () => {
  it("puts first the run that comes in level with the way out of the other", () => {
    const directRunLeavingAtForty: DirectRun = directRun({ positionBefore: 10, positionAfter: 40 });
    const directRunEnteringAtForty: DirectRun = directRun({ positionBefore: 40, positionAfter: 80 });
    expect(directRunsInLaneOrder([directRunLeavingAtForty, directRunEnteringAtForty])).toEqual([directRunEnteringAtForty, directRunLeavingAtForty]);
    expect(directRunsInLaneOrder([directRunEnteringAtForty, directRunLeavingAtForty])).toEqual([directRunEnteringAtForty, directRunLeavingAtForty]);
  });
});
