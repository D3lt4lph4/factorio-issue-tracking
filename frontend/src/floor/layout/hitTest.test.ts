import { describe, expect, it } from "vitest";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { ParkedTank } from "../../api/generated/ParkedTank";
import type { StrayWorkItem } from "../../api/generated/StrayWorkItem";
import { madeUpOreWorkItem } from "../../stray/fixtures/oreWorkItem";
import { madeUpStrayWorkItem } from "../../stray/fixtures/strayWorkItem";
import { HALF_TILE } from "./floorMeasures";
import sampleFloorConfiguration from "./fixtures/sampleFloorConfiguration.json";
import sampleFloor from "./fixtures/sampleFloor.json";
import { FloorHitKind } from "./FloorHitKind";
import { type FloorLayout, layoutFloor } from "./floorLayout";
import type { Point, Rect } from "./geometry";
import { hitTest } from "./hitTest";
import type { BeltLayout, SiloLayout, SpillLayout, StationLayout, StorageLayout, WorkItemLayout, ParkedTankLayout } from "./line/lineLayout";
import { LinePart } from "./line/LinePart";
import type { OreLayout } from "./oreLayout";
import type { Line } from "../../api/generated/Line";
import type { LineFloor } from "../../api/generated/LineFloor";
import type { ParkedFloor } from "../../api/generated/ParkedFloor";

const floorLayout: FloorLayout = layoutFloor(sampleFloorConfiguration as FloorConfiguration, sampleFloor as FloorSnapshot);

const centreOf = (rect: Rect): Point => ({ x: rect.x + rect.w / 2, y: rect.y + rect.h / 2 });
/** How far inside the top left corner of a station the tap lands, clear of its work items. */
const CLEAR_OF_WORK_ITEMS: number = 0.2;
const PARKED_WORK_ITEM_ID: number = 901;
const SPILLED_WORK_ITEM_ID: number = 900;

describe("hitTest", (): void => {
  it("finds the work item under the tap, with its station", (): void => {
    const workItemLayout: WorkItemLayout = floorLayout.workItems.find((each: WorkItemLayout): boolean => each.on === LinePart.Belt)!;
    expect(hitTest(floorLayout, workItemLayout.centre)).toEqual({
      kind: FloorHitKind.Station,
      lineKey: workItemLayout.lineKey,
      stepLabel: workItemLayout.stepLabel,
      workItemId: workItemLayout.workItem.work_item_id,
    });
  });

  it("finds the station when the tap is on its body away from work items", (): void => {
    const reviewStationLayout: StationLayout = floorLayout.stations.find((station: StationLayout): boolean => station.step.label === "dev::review")!;
    const header: Point = { x: reviewStationLayout.rect.x + CLEAR_OF_WORK_ITEMS, y: reviewStationLayout.rect.y + CLEAR_OF_WORK_ITEMS };
    expect(hitTest(floorLayout, header)).toEqual({ kind: FloorHitKind.Station, lineKey: "development", stepLabel: "dev::review", workItemId: null });
  });

  it("finds the station a belt leads into", (): void => {
    const beltLayout: BeltLayout = floorLayout.belts.find((each: BeltLayout): boolean => each.stepLabel === "bug::triage")!;
    expect(hitTest(floorLayout, centreOf(beltLayout.rect))).toMatchObject({ kind: FloorHitKind.Station, stepLabel: "bug::triage" });
  });

  describe("the rocket silo of a line that ends", (): void => {
    const siloLayout: SiloLayout = floorLayout.silos.find((each: SiloLayout): boolean => each.lineKey === "development")!;
    const centre: Point = centreOf(siloLayout.rect);

    it("is found on its body", (): void => {
      expect(hitTest(floorLayout, centre)).toEqual({ kind: FloorHitKind.Silo, lineKey: "development" });
    });

    it("is found when work items are not drawn", (): void => {
      expect(hitTest(floorLayout, centre, { withWorkItems: false })).toEqual({ kind: FloorHitKind.Silo, lineKey: "development" });
    });
  });

  it("finds the small silo of a line that feeds another", (): void => {
    const siloLayout: SiloLayout = floorLayout.silos.find((each: SiloLayout): boolean => each.lineKey === "bugs")!;
    expect(siloLayout.small).toBe(true);
    expect(hitTest(floorLayout, centreOf(siloLayout.rect))).toEqual({ kind: FloorHitKind.Silo, lineKey: "bugs" });
  });

  describe("the parked tanks of a line", (): void => {
    const floorConfiguration: FloorConfiguration = structuredClone(sampleFloorConfiguration) as FloorConfiguration;
    const floorSnapshot: FloorSnapshot = structuredClone(sampleFloor) as FloorSnapshot;
    const parkedStrayWorkItem: StrayWorkItem = madeUpStrayWorkItem(PARKED_WORK_ITEM_ID);
    const tanks: ParkedTank[] = [
      { name: "Stale", label: "dev::stale" },
      { name: "Waiting", label: "waiting::client" },
    ];
    floorConfiguration.lines.find((line: Line): boolean => line.key === "development")!.parked_tanks = tanks;
    floorSnapshot.line_floors.find((line: LineFloor): boolean => line.key === "development")!.parked_tank_floors = tanks.map((tank: ParkedTank): ParkedFloor => ({ ...tank, stray_work_items: [parkedStrayWorkItem] }));
    const floorLayoutWithTanks: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);

    it.each([true, false])("are each found by the line and their own label, with work items drawn: %s", (withWorkItems: boolean): void => {
      expect(floorLayoutWithTanks.parkedTanks.map((tank: ParkedTankLayout): string => tank.label)).toEqual(["dev::stale", "waiting::client"]);
      for (const parkedTankLayout of floorLayoutWithTanks.parkedTanks) {
        expect(hitTest(floorLayoutWithTanks, centreOf(parkedTankLayout.rect), { withWorkItems })).toEqual({ kind: FloorHitKind.Parked, lineKey: "development", label: parkedTankLayout.label });
      }
    });
  });

  describe("the work items on no station", (): void => {
    const floorSnapshot: FloorSnapshot = structuredClone(sampleFloor) as FloorSnapshot;
    const strayWorkItem: StrayWorkItem = madeUpStrayWorkItem(SPILLED_WORK_ITEM_ID);
    floorSnapshot.line_floors.find((line: LineFloor): boolean => line.key === "development")!.spilled_work_items = [strayWorkItem];
    floorSnapshot.ore_patches = [{ name: "support", work_item_count: 1, ore_work_items: [madeUpOreWorkItem(SPILLED_WORK_ITEM_ID)] }];
    const floorLayoutWithStrays: FloorLayout = layoutFloor({ ...(sampleFloorConfiguration as FloorConfiguration), ore_factory_name: "Main" }, floorSnapshot);
    const oreLayout: OreLayout = floorLayoutWithStrays.ores[0]!;
    const centre: Point = centreOf(oreLayout.rect);

    it("finds the work items spilled beside a line", (): void => {
      const spillLayout: SpillLayout = floorLayoutWithStrays.spills[0]!;
      expect(hitTest(floorLayoutWithStrays, centreOf(spillLayout.rect))).toEqual({ kind: FloorHitKind.Spill, lineKey: "development" });
    });

    it("finds an ore patch on its body", (): void => {
      expect(hitTest(floorLayoutWithStrays, centre)).toEqual({ kind: FloorHitKind.Ore, name: "support" });
    });

    it("finds an ore patch on the name above it", (): void => {
      expect(hitTest(floorLayoutWithStrays, { x: centre.x, y: oreLayout.rect.y - HALF_TILE })).toEqual({ kind: FloorHitKind.Ore, name: "support" });
    });

    it("finds an ore patch when work items are not drawn", (): void => {
      expect(hitTest(floorLayoutWithStrays, centre, { withWorkItems: false })).toEqual({ kind: FloorHitKind.Ore, name: "support" });
    });
  });

  describe("the storage tank", (): void => {
    const storageLayout: StorageLayout = floorLayout.storages.find((each: StorageLayout): boolean => each.lineKey === "development")!;
    const centre: Point = centreOf(storageLayout.rect);

    it("is found on its body", (): void => {
      expect(hitTest(floorLayout, centre)).toEqual({ kind: FloorHitKind.Storage, lineKey: "development" });
    });

    it("is found on the name above it", (): void => {
      expect(hitTest(floorLayout, { x: centre.x, y: storageLayout.rect.y - HALF_TILE })).toEqual({ kind: FloorHitKind.Storage, lineKey: "development" });
    });

    it("is found when work items are not drawn", (): void => {
      expect(hitTest(floorLayout, centre, { withWorkItems: false })).toEqual({ kind: FloorHitKind.Storage, lineKey: "development" });
    });
  });

  it("finds nothing on the bare floor", (): void => {
    const cornerOfTheFloor: Point = { x: 0.1, y: 0.1 };
    expect(hitTest(floorLayout, cornerOfTheFloor)).toBeNull();
  });

  it("finds the station instead of the work item when work items are not drawn", (): void => {
    const workItemLayout: WorkItemLayout = floorLayout.workItems.find((each: WorkItemLayout): boolean => each.on === LinePart.Station)!;
    expect(hitTest(floorLayout, workItemLayout.centre, { withWorkItems: false })).toEqual({ kind: FloorHitKind.Station, lineKey: workItemLayout.lineKey, stepLabel: workItemLayout.stepLabel, workItemId: null });
  });
});
