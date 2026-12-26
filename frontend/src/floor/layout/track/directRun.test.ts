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

const EARLIER_POSITION: number = 10;
const LATER_POSITION: number = 30;

describe("directRunBetween", (): void => {
  it("is the same whichever gate the track leaves first", (): void => {
    expect(directRunBetween(gateAfter(LATER_POSITION), gateBefore(EARLIER_POSITION))).toEqual(directRunBetween(gateBefore(EARLIER_POSITION), gateAfter(LATER_POSITION)));
  });

  it("joins two gates exactly face to face by a run of no length", (): void => {
    expect(runLength(directRunBetween(gateBefore(EARLIER_POSITION), gateAfter(EARLIER_POSITION))!)).toBe(0);
  });

  it("does not join two gates too little apart for a track to turn twice", (): void => {
    expect(directRunBetween(gateBefore(EARLIER_POSITION), gateAfter(EARLIER_POSITION + TRACK_PITCH - 1))).toBeNull();
  });
});

describe("directRunsInLaneOrder", (): void => {
  it("puts first the run that comes in level with the way out of the other", (): void => {
    const SHARED_POSITION: number = 40;
    const directRunLeavingThere: DirectRun = directRun({ positionBefore: EARLIER_POSITION, positionAfter: SHARED_POSITION });
    const directRunEnteringThere: DirectRun = directRun({ positionBefore: SHARED_POSITION, positionAfter: 80 });
    expect(directRunsInLaneOrder([directRunLeavingThere, directRunEnteringThere])).toEqual([directRunEnteringThere, directRunLeavingThere]);
    expect(directRunsInLaneOrder([directRunEnteringThere, directRunLeavingThere])).toEqual([directRunEnteringThere, directRunLeavingThere]);
  });
});
