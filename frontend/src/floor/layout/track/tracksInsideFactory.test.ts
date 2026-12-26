import { describe, expect, it } from "vitest";
import { TRACK_PITCH, YARD_WIDTH } from "../floorMeasures";
import { type Rect, type Size, overlaps } from "../geometry";
import { type TracksInsideFactory, type WagonStop, layTrainStation, layYard, yardWidth } from "./tracksInsideFactory";

describe("layTrainStation", () => {
  const wagonStops: WagonStop[] = [
    { centreX: 5, loadedWorkItemCount: 3 },
    { centreX: 15, loadedWorkItemCount: 0 },
    { centreX: 45, loadedWorkItemCount: 1 },
  ];
  const stationTracksInsideFactory: TracksInsideFactory = layTrainStation({ factoryWidth: 70, topTrackCentreY: 20, trackCount: 3, wagonStops });

  it("runs its tracks side by side under one another", () => {
    expect(stationTracksInsideFactory.centreLinePositions).toEqual([20, 20 + TRACK_PITCH, 20 + 2 * TRACK_PITCH]);
  });

  it("stops the train of every track half-way between the first platform and the last", () => {
    expect(stationTracksInsideFactory.stopPoints.map(({ x }) => x)).toEqual([25, 25, 25]);
  });

  it("stops the train of every track at half the width of a factory whose columns have no platform", () => {
    const { stopPoints }: TracksInsideFactory = layTrainStation({ factoryWidth: 70, topTrackCentreY: 20, trackCount: 2, wagonStops: [] });
    expect(stopPoints.map(({ x }) => x)).toEqual([35, 35]);
  });

  it("builds no platform, as the columns have theirs", () => {
    expect(stationTracksInsideFactory.yardPlatformRects).toEqual([]);
  });
});

describe("layYard", () => {
  const factorySize: Size = { width: 60, height: 30 };

  it("stops the train of every track at half the height of the factory", () => {
    expect(layYard(factorySize, 3).stopPoints.map(({ y }) => y)).toEqual([15, 15, 15]);
  });

  it("builds a platform of its own for each track, inside the ground the yard adds", () => {
    const { yardPlatformRects }: TracksInsideFactory = layYard(factorySize, 3);
    expect(yardPlatformRects).toHaveLength(3);
    for (const platformRect of yardPlatformRects) {
      expect(platformRect.x).toBeGreaterThanOrEqual(factorySize.width - yardWidth(3));
    }
  });

  it("keeps every platform clear of every track", () => {
    const { centreLinePositions, yardPlatformRects }: TracksInsideFactory = layYard(factorySize, 4);
    const trackGrounds: Rect[] = centreLinePositions.map((centreX) => ({ x: centreX - 1, y: 0, w: 2, h: factorySize.height }));
    expect(yardPlatformRects.some((platformRect) => trackGrounds.some((trackGround) => overlaps(platformRect, trackGround)))).toBe(false);
  });
});

describe("yardWidth", () => {
  it("is nothing on a floor without tracks", () => {
    expect([yardWidth(0), yardWidth(1)]).toEqual([0, YARD_WIDTH]);
  });
});
