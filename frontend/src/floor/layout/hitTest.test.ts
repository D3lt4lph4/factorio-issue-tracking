import { describe, expect, it } from "vitest";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { ParkedTank } from "../../api/generated/ParkedTank";
import type { StrayWorkItem } from "../../api/generated/StrayWorkItem";
import sampleFloorConfiguration from "./fixtures/sampleFloorConfiguration.json";
import sampleFloor from "./fixtures/sampleFloor.json";
import { FloorHitKind } from "./FloorHitKind";
import { type FloorLayout, layoutFloor } from "./floorLayout";
import type { Point } from "./geometry";
import { hitTest } from "./hitTest";
import type { BeltLayout, SiloLayout, SpillLayout, StationLayout, StorageLayout, WorkItemLayout } from "./line/lineLayout";
import { LinePart } from "./line/LinePart";
import type { OreLayout } from "./oreLayout";

const floorLayout: FloorLayout = layoutFloor(sampleFloorConfiguration as FloorConfiguration, sampleFloor as FloorSnapshot);

describe("hitTest", () => {
  it("finds the work item under the tap, with its station", () => {
    const workItemLayout: WorkItemLayout = floorLayout.workItems.find((each) => each.on === LinePart.Belt)!;
    expect(hitTest(floorLayout, workItemLayout.centre)).toEqual({
      kind: FloorHitKind.Station,
      lineKey: workItemLayout.lineKey,
      stepLabel: workItemLayout.stepLabel,
      workItemId: workItemLayout.workItem.work_item_id,
    });
  });

  it("finds the station when the tap is on its body away from work items", () => {
    const reviewStationLayout: StationLayout = floorLayout.stations.find((station) => station.step.label === "dev::review")!;
    const header: Point = { x: reviewStationLayout.rect.x + 0.2, y: reviewStationLayout.rect.y + 0.2 };
    expect(hitTest(floorLayout, header)).toEqual({ kind: FloorHitKind.Station, lineKey: "development", stepLabel: "dev::review", workItemId: null });
  });

  it("finds the station a belt leads into", () => {
    const beltLayout: BeltLayout = floorLayout.belts.find((each) => each.stepLabel === "bug::triage")!;
    const middle: Point = { x: beltLayout.rect.x + beltLayout.rect.w / 2, y: beltLayout.rect.y + beltLayout.rect.h / 2 };
    expect(hitTest(floorLayout, middle)).toMatchObject({ kind: FloorHitKind.Station, stepLabel: "bug::triage" });
  });

  it("finds the rocket silo of a line that ends", () => {
    const siloLayout: SiloLayout = floorLayout.silos.find((each) => each.lineKey === "development")!;
    const centre: Point = { x: siloLayout.rect.x + siloLayout.rect.w / 2, y: siloLayout.rect.y + siloLayout.rect.h / 2 };
    expect(hitTest(floorLayout, centre)).toEqual({ kind: FloorHitKind.Silo, lineKey: "development" });
    expect(hitTest(floorLayout, centre, { withWorkItems: false })).toEqual({ kind: FloorHitKind.Silo, lineKey: "development" });
  });

  it("finds the small silo of a line that feeds another", () => {
    const siloLayout: SiloLayout = floorLayout.silos.find((each) => each.lineKey === "bugs")!;
    expect(siloLayout.small).toBe(true);
    const centre: Point = { x: siloLayout.rect.x + siloLayout.rect.w / 2, y: siloLayout.rect.y + siloLayout.rect.h / 2 };
    expect(hitTest(floorLayout, centre)).toEqual({ kind: FloorHitKind.Silo, lineKey: "bugs" });
  });

  it("finds a parked tank by the line it belongs to, with its label", () => {
    const floorConfiguration: FloorConfiguration = structuredClone(sampleFloorConfiguration) as FloorConfiguration;
    const floorSnapshot: FloorSnapshot = structuredClone(sampleFloor) as FloorSnapshot;
    const parked: StrayWorkItem = { work_item_id: 901, iid: 901, project_path: "group/project", title: "Parked", web_url: "https://gitlab.example/901", assignees: [], feature_ids: [], client_key: null, labels: [], updated_at: "2026-11-03T09:00:00Z" };
    const tanks: ParkedTank[] = [
      { name: "Stale", label: "dev::stale" },
      { name: "Waiting", label: "waiting::client" },
    ];
    floorConfiguration.lines.find((line) => line.key === "development")!.parked = tanks;
    floorSnapshot.line_floors.find((line) => line.key === "development")!.parked_tank_floors = tanks.map((tank) => ({ ...tank, stray_work_items: [parked] }));
    const floorLayoutWithTanks: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    expect(floorLayoutWithTanks.parkedTanks.map((tank) => tank.label)).toEqual(["dev::stale", "waiting::client"]);
    for (const parkedTankLayout of floorLayoutWithTanks.parkedTanks) {
      const centre: Point = { x: parkedTankLayout.rect.x + parkedTankLayout.rect.w / 2, y: parkedTankLayout.rect.y + parkedTankLayout.rect.h / 2 };
      expect(hitTest(floorLayoutWithTanks, centre)).toEqual({ kind: FloorHitKind.Parked, lineKey: "development", label: parkedTankLayout.label });
      expect(hitTest(floorLayoutWithTanks, centre, { withWorkItems: false })).toEqual({ kind: FloorHitKind.Parked, lineKey: "development", label: parkedTankLayout.label });
    }
  });

  describe("the work items on no station", () => {
    const floorSnapshot: FloorSnapshot = structuredClone(sampleFloor) as FloorSnapshot;
    const stray: StrayWorkItem = { work_item_id: 900, iid: 900, project_path: "group/project", title: "Stray", web_url: "https://gitlab.example/900", assignees: [], feature_ids: [], client_key: null, labels: [], updated_at: "2026-11-03T09:00:00Z" };
    floorSnapshot.line_floors.find((line) => line.key === "development")!.spilled_work_items = [stray];
    floorSnapshot.ore_patches = [{ name: "support", work_item_count: 1, stray_work_items: [stray] }];
    const floorLayoutWithStrays: FloorLayout = layoutFloor({ ...(sampleFloorConfiguration as FloorConfiguration), ore_factory_name: "Main" }, floorSnapshot);
    const oreLayout: OreLayout = floorLayoutWithStrays.ores[0]!;
    const centre: Point = { x: oreLayout.rect.x + oreLayout.rect.w / 2, y: oreLayout.rect.y + oreLayout.rect.h / 2 };

    it("finds the work items spilled beside a line", () => {
      const spillLayout: SpillLayout = floorLayoutWithStrays.spills[0]!;
      expect(hitTest(floorLayoutWithStrays, { x: spillLayout.rect.x + spillLayout.rect.w / 2, y: spillLayout.rect.y + spillLayout.rect.h / 2 })).toEqual({ kind: FloorHitKind.Spill, lineKey: "development" });
    });

    it("finds an ore patch on its body", () => {
      expect(hitTest(floorLayoutWithStrays, centre)).toEqual({ kind: FloorHitKind.Ore, name: "support" });
    });

    it("finds an ore patch on the name above it", () => {
      expect(hitTest(floorLayoutWithStrays, { x: centre.x, y: oreLayout.rect.y - 0.5 })).toEqual({ kind: FloorHitKind.Ore, name: "support" });
    });

    it("finds an ore patch when work items are not drawn", () => {
      expect(hitTest(floorLayoutWithStrays, centre, { withWorkItems: false })).toEqual({ kind: FloorHitKind.Ore, name: "support" });
    });
  });

  describe("the storage tank", () => {
    const storageLayout: StorageLayout = floorLayout.storages.find((each) => each.lineKey === "development")!;
    const centre: Point = { x: storageLayout.rect.x + storageLayout.rect.w / 2, y: storageLayout.rect.y + storageLayout.rect.h / 2 };

    it("is found on its body", () => {
      expect(hitTest(floorLayout, centre)).toEqual({ kind: FloorHitKind.Storage, lineKey: "development" });
    });

    it("is found on the name above it", () => {
      expect(hitTest(floorLayout, { x: centre.x, y: storageLayout.rect.y - 0.5 })).toEqual({ kind: FloorHitKind.Storage, lineKey: "development" });
    });

    it("is found when work items are not drawn", () => {
      expect(hitTest(floorLayout, centre, { withWorkItems: false })).toEqual({ kind: FloorHitKind.Storage, lineKey: "development" });
    });
  });

  it("finds nothing on the bare floor", () => {
    expect(hitTest(floorLayout, { x: 0.1, y: 0.1 })).toBeNull();
  });

  it("finds the station instead of the work item when work items are not drawn", () => {
    const workItemLayout: WorkItemLayout = floorLayout.workItems.find((each) => each.on === LinePart.Station)!;
    expect(hitTest(floorLayout, workItemLayout.centre, { withWorkItems: false })).toEqual({ kind: FloorHitKind.Station, lineKey: workItemLayout.lineKey, stepLabel: workItemLayout.stepLabel, workItemId: null });
  });
});
