import { describe, expect, it } from "vitest";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import { StationState } from "../../api/servedList/StationState";
import type { FactoryLayout } from "./factory/factoryLayout";
import type { FloorConfigurationWithSnapshot } from "./fixtures/madeUpFloor";
import type { RecordedFloorName } from "./fixtures/RecordedFloorName";
import sampleFloorConfiguration from "./fixtures/sampleFloorConfiguration.json";
import { recordedFloors } from "./fixtures/recordedFloors";
import sampleFloor from "./fixtures/sampleFloor.json";
import { type FloorLayout, layoutFloor } from "./floorLayout";
import { type Rect, type Size, contains } from "./geometry";
import { factoryFrame, initialFrame } from "./initialFrame";
import type { StationLayout } from "./line/lineLayout";

const floorLayout: FloorLayout = layoutFloor(sampleFloorConfiguration as FloorConfiguration, sampleFloor as FloorSnapshot);

const { threeFactories }: Record<RecordedFloorName, FloorConfigurationWithSnapshot> = recordedFloors;
const floorLayoutOfThreeFactories: FloorLayout = layoutFloor(threeFactories.floorConfiguration, threeFactories.floorSnapshot);

const WIDE_VIEW: Size = { width: 1440, height: 780 };
const PHONE_VIEW: Size = { width: 390, height: 520 };

describe("factoryFrame", (): void => {
  describe("the frame of one factory", (): void => {
    it("holds the whole factory", (): void => {
      const mainFactoryLayout: FactoryLayout = floorLayout.factories.find((factory: FactoryLayout): boolean => factory.factoryKey === "Main")!;
      const frameRect: Rect = factoryFrame(floorLayout, "Main")!;
      expect(contains(frameRect, { x: mainFactoryLayout.rect.x, y: mainFactoryLayout.rect.y })).toBe(true);
      expect(contains(frameRect, { x: mainFactoryLayout.rect.x + mainFactoryLayout.rect.w, y: mainFactoryLayout.rect.y + mainFactoryLayout.rect.h })).toBe(true);
    });

    it("is null for a factory the floor does not have", (): void => {
      // The sample floor has no line shipping by train.
      expect(factoryFrame(floorLayout, "Clients")).toBeNull();
    });
  });
});

describe("initialFrame", (): void => {
  it("shows the whole floor of a single factory on a wide view", (): void => {
    expect(initialFrame(floorLayout, WIDE_VIEW)).toEqual({ x: 0, y: 0, w: floorLayout.width, h: floorLayout.height });
  });

  it("opens on the first factory when the floor has several", (): void => {
    expect(initialFrame(floorLayoutOfThreeFactories, WIDE_VIEW)).toEqual(factoryFrame(floorLayoutOfThreeFactories, "Main"));
  });

  it("frames the height of the first factory, inside it, on a phone when the floor has several", (): void => {
    const firstFactoryRect: Rect = floorLayoutOfThreeFactories.factories[0]!.rect;
    const frameRect: Rect = initialFrame(floorLayoutOfThreeFactories, PHONE_VIEW);
    expect([frameRect.y, frameRect.h]).toEqual([firstFactoryRect.y, firstFactoryRect.h]);
    expect(frameRect.x).toBeGreaterThanOrEqual(firstFactoryRect.x);
    expect(frameRect.x + frameRect.w).toBeLessThanOrEqual(firstFactoryRect.x + firstFactoryRect.w);
  });

  describe("the frame of a phone", (): void => {
    const frameRect: Rect = initialFrame(floorLayout, PHONE_VIEW);

    it("takes the whole height of the floor", (): void => {
      expect(frameRect.h).toBe(floorLayout.height);
      expect(frameRect.y).toBe(0);
    });

    it("has the shape of the view", (): void => {
      expect(frameRect.w / frameRect.h).toBeCloseTo(PHONE_VIEW.width / PHONE_VIEW.height);
    });

    it("holds the first bottleneck", (): void => {
      const reviewStationLayout: StationLayout = floorLayout.stations.find((station: StationLayout): boolean => station.stationFloor.station_state === StationState.Bottleneck)!;
      expect(frameRect.x).toBeLessThan(reviewStationLayout.rect.x);
      expect(frameRect.x + frameRect.w).toBeGreaterThan(reviewStationLayout.rect.x + reviewStationLayout.rect.w);
    });

    it("ends inside the floor", (): void => {
      expect(frameRect.x + frameRect.w).toBeLessThanOrEqual(floorLayout.width);
    });
  });

  it("centres a phone on the first blocked station when no station is a bottleneck, without leaving the floor", (): void => {
    const blockedFloorLayout: FloorLayout = structuredClone(floorLayout);
    for (const station of blockedFloorLayout.stations) {
      if (station.stationFloor.station_state === StationState.Bottleneck) {
        station.stationFloor = { ...station.stationFloor, station_state: StationState.Running };
      }
    }
    const doingStationLayout: StationLayout = blockedFloorLayout.stations.find((station: StationLayout): boolean => station.stationFloor.station_state === StationState.Blocked)!;
    const frameRect: Rect = initialFrame(blockedFloorLayout, PHONE_VIEW);
    expect(frameRect.x + frameRect.w / 2).toBeCloseTo(Math.min(blockedFloorLayout.width - frameRect.w / 2, doingStationLayout.rect.x + doingStationLayout.rect.w / 2));
  });
});
