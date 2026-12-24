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
    features,
    client: null,
    labels: [],
    updated_at: "2026-11-03T09:00:00Z",
  };
}

describe("cardProgress", () => {
  it("gives the open work items of the feature, then the released ones out of all", () => {
    const feature = { feature_id: 7, title: "Billing", web_url: null, released: 3, open: 9, not_started: 2, stuck: null };
    expect(cardProgress(feature)).toBe("9 open · 3 of 12 released");
  });
});

describe("openWorkItemCountWithoutFeature", () => {
  it("counts the open work items of no feature at the stations, in the storages, parked, spilled and ore", () => {
    const snapshot = {
      lines: [
        {
          stations: [{ items: [item(1, [7]), item(2, [])] }],
          storage: { items: [item(3, []), item(4, [7])] },
          parked: [{ items: [item(5, [])] }],
          spilled: [item(6, []), item(7, [7])],
        },
        { stations: [], storage: null, parked: [], spilled: [item(8, [])] },
      ],
      ore: [{ items: [item(9, []), item(10, [7])] }],
    } as unknown as FloorSnapshot;
    // Items 2, 3, 5, 6, 8 and 9.
    expect(openWorkItemCountWithoutFeature(snapshot)).toBe(6);
  });
});
