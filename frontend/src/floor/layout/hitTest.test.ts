import { describe, expect, it } from "vitest";
import type { Factory } from "../../api/generated/Factory";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import sampleFactory from "./fixtures/sampleFactory.json";
import sampleFloor from "./fixtures/sampleFloor.json";
import { layoutFloor } from "./floorLayout";
import { hitTest } from "./hitTest";

const layout = layoutFloor(sampleFactory as Factory, sampleFloor as FloorSnapshot);

describe("hitTest", () => {
  it("finds the work item under the tap, with its station", () => {
    const placed = layout.items.find((each) => each.on === "belt")!;
    expect(hitTest(layout, placed.centre)).toEqual({
      kind: "station",
      lineKey: placed.lineKey,
      stepLabel: placed.stepLabel,
      workItemId: placed.item.work_item_id,
    });
  });

  it("finds the station when the tap is on its body away from items", () => {
    const review = layout.stations.find((station) => station.step.label === "dev::review")!;
    const header = { x: review.rect.x + 0.2, y: review.rect.y + 0.2 };
    expect(hitTest(layout, header)).toEqual({ kind: "station", lineKey: "development", stepLabel: "dev::review", workItemId: null });
  });

  it("finds the station a belt leads into", () => {
    const belt = layout.belts.find((each) => each.stepLabel === "bug::triage")!;
    const middle = { x: belt.rect.x + belt.rect.w / 2, y: belt.rect.y + belt.rect.h / 2 };
    expect(hitTest(layout, middle)).toMatchObject({ kind: "station", stepLabel: "bug::triage" });
  });

  it("finds the rocket silo of a line that ends", () => {
    const silo = layout.silos.find((each) => each.lineKey === "development")!;
    const centre = { x: silo.rect.x + silo.rect.w / 2, y: silo.rect.y + silo.rect.h / 2 };
    expect(hitTest(layout, centre)).toEqual({ kind: "silo", lineKey: "development" });
    expect(hitTest(layout, centre, 0, false)).toEqual({ kind: "silo", lineKey: "development" });
  });

  it("finds the small silo of a line that feeds another", () => {
    const silo = layout.silos.find((each) => each.lineKey === "bugs")!;
    expect(silo.small).toBe(true);
    const centre = { x: silo.rect.x + silo.rect.w / 2, y: silo.rect.y + silo.rect.h / 2 };
    expect(hitTest(layout, centre)).toEqual({ kind: "silo", lineKey: "bugs" });
  });

  it("finds a parked tank by its line and its label", () => {
    const factory = structuredClone(sampleFactory) as Factory;
    const floor = structuredClone(sampleFloor) as FloorSnapshot;
    const parked = { work_item_id: 901, iid: 901, project_path: "group/project", title: "Parked", web_url: "https://gitlab.example/901", assignees: [], feature_ids: [], client_key: null, labels: [], updated_at: "2026-11-03T09:00:00Z" };
    const tanks = [
      { name: "Stale", label: "dev::stale" },
      { name: "Waiting", label: "waiting::client" },
    ];
    factory.lines.find((line) => line.key === "development")!.parked = tanks;
    floor.line_floors.find((line) => line.key === "development")!.parked_tank_floors = tanks.map((tank) => ({ ...tank, stray_items: [parked] }));
    const withTanks = layoutFloor(factory, floor);
    expect(withTanks.parkedTanks.map((tank) => tank.label)).toEqual(["dev::stale", "waiting::client"]);
    for (const tank of withTanks.parkedTanks) {
      const centre = { x: tank.rect.x + tank.rect.w / 2, y: tank.rect.y + tank.rect.h / 2 };
      expect(hitTest(withTanks, centre)).toEqual({ kind: "parked", lineKey: "development", label: tank.label });
      expect(hitTest(withTanks, centre, 0, false)).toEqual({ kind: "parked", lineKey: "development", label: tank.label });
    }
  });

  it("finds the items spilled beside a line and an ore patch, on its body and on its name above", () => {
    const floor = structuredClone(sampleFloor) as FloorSnapshot;
    const stray = { work_item_id: 900, iid: 900, project_path: "group/project", title: "Stray", web_url: "https://gitlab.example/900", assignees: [], feature_ids: [], client_key: null, labels: [], updated_at: "2026-11-03T09:00:00Z" };
    floor.line_floors.find((line) => line.key === "development")!.spilled_items = [stray];
    floor.ore_patches = [{ name: "support", work_item_count: 1, stray_items: [stray] }];
    const strays = layoutFloor(sampleFactory as Factory, floor);
    const spill = strays.spills[0]!;
    expect(hitTest(strays, { x: spill.rect.x + spill.rect.w / 2, y: spill.rect.y + spill.rect.h / 2 })).toEqual({ kind: "spill", lineKey: "development" });
    const ore = strays.ores[0]!;
    const centre = { x: ore.rect.x + ore.rect.w / 2, y: ore.rect.y + ore.rect.h / 2 };
    expect(hitTest(strays, centre)).toEqual({ kind: "ore", name: "support" });
    expect(hitTest(strays, { x: centre.x, y: ore.rect.y - 0.5 })).toEqual({ kind: "ore", name: "support" });
    expect(hitTest(strays, centre, 0, false)).toEqual({ kind: "ore", name: "support" });
  });

  it("finds the storage tank, on its body and on its name above", () => {
    const tank = layout.storages.find((each) => each.lineKey === "development")!;
    const centre = { x: tank.rect.x + tank.rect.w / 2, y: tank.rect.y + tank.rect.h / 2 };
    expect(hitTest(layout, centre)).toEqual({ kind: "storage", lineKey: "development" });
    expect(hitTest(layout, { x: centre.x, y: tank.rect.y - 0.5 })).toEqual({ kind: "storage", lineKey: "development" });
    expect(hitTest(layout, centre, 0, false)).toEqual({ kind: "storage", lineKey: "development" });
  });

  it("finds nothing on the bare floor", () => {
    expect(hitTest(layout, { x: 0.1, y: 0.1 })).toBeNull();
  });

  it("finds the station instead of the item when items are not drawn", () => {
    const placed = layout.items.find((each) => each.on === "station")!;
    expect(hitTest(layout, placed.centre, 0, false)).toEqual({ kind: "station", lineKey: placed.lineKey, stepLabel: placed.stepLabel, workItemId: null });
  });
});
