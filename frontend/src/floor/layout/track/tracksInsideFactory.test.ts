import { describe, expect, it } from "vitest";
import { TRACK_PITCH, YARD_WIDTH } from "../floorMeasures";
import { type Rect, type Size, overlaps, type Point } from "../geometry";
import { type TracksInsideFactory, type WagonStop, layTrainStation, layYard, yardWidth } from "./tracksInsideFactory";

/** A platform's wagon stop; what its wagon is loaded with changes nothing to the tracks. */
function wagonStopAt(centreX: number): WagonStop {
  return { centreX, loadedWorkItemCount: 0 };
}

describe("layTrainStation", (): void => {
  const FIRST_PLATFORM_X: number = 5;
  const LAST_PLATFORM_X: number = 45;
  const MIDDLE_PLATFORM_X: number = 15;
  const FACTORY_WIDTH: number = 70;
  const TOP_TRACK_Y: number = 20;
  const wagonStops: WagonStop[] = [wagonStopAt(FIRST_PLATFORM_X), wagonStopAt(MIDDLE_PLATFORM_X), wagonStopAt(LAST_PLATFORM_X)];
  const stationTracksInsideFactory: TracksInsideFactory = layTrainStation({ factoryWidth: FACTORY_WIDTH, topTrackCentreY: TOP_TRACK_Y, trackCount: 3, wagonStops });

  it("runs its tracks side by side under one another", (): void => {
    expect(stationTracksInsideFactory.centreLinePositions).toEqual([TOP_TRACK_Y, TOP_TRACK_Y + TRACK_PITCH, TOP_TRACK_Y + 2 * TRACK_PITCH]);
  });

  it("stops the train of every track half-way between the first platform and the last", (): void => {
    expect(stationTracksInsideFactory.stopPoints.map(({ x }: Point): number => x)).toEqual(Array(3).fill((FIRST_PLATFORM_X + LAST_PLATFORM_X) / 2));
  });

  it("stops the train of every track at half the width of a factory whose columns have no platform", (): void => {
    const { stopPoints }: TracksInsideFactory = layTrainStation({ factoryWidth: FACTORY_WIDTH, topTrackCentreY: TOP_TRACK_Y, trackCount: 2, wagonStops: [] });
    expect(stopPoints.map(({ x }: Point): number => x)).toEqual([FACTORY_WIDTH / 2, FACTORY_WIDTH / 2]);
  });

  it("builds no platform, as the columns have theirs", (): void => {
    expect(stationTracksInsideFactory.yardPlatformRects).toEqual([]);
  });
});

describe("layYard", (): void => {
  const factorySize: Size = { width: 60, height: 30 };

  it("stops the train of every track at half the height of the factory", (): void => {
    expect(layYard(factorySize, 3).stopPoints.map(({ y }: Point): number => y)).toEqual(Array(3).fill(factorySize.height / 2));
  });

  it("builds a platform of its own for each track, inside the ground the yard adds", (): void => {
    const TRACK_COUNT: number = 3;
    const { yardPlatformRects }: TracksInsideFactory = layYard(factorySize, TRACK_COUNT);
    expect(yardPlatformRects).toHaveLength(TRACK_COUNT);
    for (const platformRect of yardPlatformRects) {
      expect(platformRect.x).toBeGreaterThanOrEqual(factorySize.width - yardWidth(TRACK_COUNT));
    }
  });

  it("keeps every platform clear of every track", (): void => {
    const { centreLinePositions, yardPlatformRects }: TracksInsideFactory = layYard(factorySize, 4);
    const trackGrounds: Rect[] = centreLinePositions.map((centreX: number): Rect => ({ x: centreX - 1, y: 0, w: 2, h: factorySize.height }));
    expect(yardPlatformRects.some((platformRect: Rect): boolean => trackGrounds.some((trackGround: Rect): boolean => overlaps(platformRect, trackGround)))).toBe(false);
  });
});

describe("yardWidth", (): void => {
  it("is nothing on a floor without tracks", (): void => {
    expect(yardWidth(0)).toBe(0);
  });

  it("is the width of one yard in a factory with one track", (): void => {
    expect(yardWidth(1)).toBe(YARD_WIDTH);
  });
});
