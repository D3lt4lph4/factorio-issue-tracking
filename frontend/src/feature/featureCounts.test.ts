import { describe, expect, it } from "vitest";
import type { FeatureProgress } from "../api/generated/FeatureProgress";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import { cardProgress, openWorkItemCountWithoutFeature } from "./featureCounts";

function strayWorkItem(id: number, features: number[]): StrayWorkItem {
  return {
    work_item_id: id,
    iid: id,
    project_path: "group/project",
    title: `Item ${id}`,
    web_url: "https://gitlab.example/item",
    assignees: [],
    feature_ids: features,
    client_key: null,
    labels: [],
    updated_at: "2026-11-03T09:00:00Z",
  };
}

describe("cardProgress", () => {
  it("gives the open work items of the feature, then the released ones out of all", () => {
    const feature: FeatureProgress = { feature_id: 7, title: "Billing", web_url: null, released_work_item_count: 3, open_work_item_count: 9, not_started_work_item_count: 2, stuck_at: null };
    expect(cardProgress(feature)).toBe("9 open · 3 of 12 released");
  });
});

describe("openWorkItemCountWithoutFeature", () => {
  it("counts the open work items of no feature wherever they are: station, storage, parked tank, spill, ore patch", () => {
    const floorSnapshot: FloorSnapshot = {
      line_floors: [
        {
          station_floors: [{ floor_work_items: [strayWorkItem(1, [7]), strayWorkItem(2, [])] }],
          storage_floor: { stored_work_items: [strayWorkItem(3, []), strayWorkItem(4, [7])] },
          parked_tank_floors: [{ stray_work_items: [strayWorkItem(5, [])] }],
          spilled_work_items: [strayWorkItem(6, []), strayWorkItem(7, [7])],
        },
        { station_floors: [], storage_floor: null, parked_tank_floors: [], spilled_work_items: [strayWorkItem(8, [])] },
      ],
      ore_patches: [{ stray_work_items: [strayWorkItem(9, []), strayWorkItem(10, [7])] }],
    } as unknown as FloorSnapshot;
    // Items 2, 3, 5, 6, 8 and 9.
    expect(openWorkItemCountWithoutFeature(floorSnapshot)).toBe(6);
  });
});
