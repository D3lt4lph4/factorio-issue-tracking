import { describe, expect, it } from "vitest";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { StrayItem } from "../api/generated/StrayItem";
import { cardProgress, openWorkItemCountWithoutFeature } from "./featureCounts";

function item(id: number, features: number[]): StrayItem {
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
    const feature = { feature_id: 7, title: "Billing", web_url: null, released_work_item_count: 3, open_work_item_count: 9, not_started_work_item_count: 2, stuck_at: null };
    expect(cardProgress(feature)).toBe("9 open · 3 of 12 released");
  });
});

describe("openWorkItemCountWithoutFeature", () => {
  it("counts the open work items of no feature at the stations, in the storages, parked, spilled and ore", () => {
    const snapshot = {
      line_floors: [
        {
          station_floors: [{ floor_items: [item(1, [7]), item(2, [])] }],
          storage_floor: { stored_items: [item(3, []), item(4, [7])] },
          parked_tank_floors: [{ stray_items: [item(5, [])] }],
          spilled_items: [item(6, []), item(7, [7])],
        },
        { station_floors: [], storage_floor: null, parked_tank_floors: [], spilled_items: [item(8, [])] },
      ],
      ore_patches: [{ stray_items: [item(9, []), item(10, [7])] }],
    } as unknown as FloorSnapshot;
    // Items 2, 3, 5, 6, 8 and 9.
    expect(openWorkItemCountWithoutFeature(snapshot)).toBe(6);
  });
});
