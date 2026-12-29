import { describe, expect, it } from "vitest";
import type { FeatureProgress } from "../api/generated/FeatureProgress";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import type { OreWorkItem } from "../api/generated/OreWorkItem";
import { madeUpOreWorkItem } from "../stray/fixtures/oreWorkItem";
import { madeUpStrayWorkItem } from "../stray/fixtures/strayWorkItem";
import { cardProgress, openWorkItemCountWithoutFeature } from "./featureCounts";

const FEATURE_ID: string = "7";

function oreWorkItem(id: number, featureIds: string[]): OreWorkItem {
  return madeUpOreWorkItem(id, { feature_ids: featureIds });
}

function strayWorkItem(id: number, featureIds: string[]): StrayWorkItem {
  return madeUpStrayWorkItem(id, { feature_ids: featureIds });
}

describe("cardProgress", (): void => {
  it("gives the open work items of the feature, then the released ones out of all", (): void => {
    const featureProgress: FeatureProgress = { feature_id: FEATURE_ID, title: "Billing", web_url: null, released_work_item_count: 3, open_work_item_count: 9, not_started_work_item_count: 2, stuck_at: null };
    expect(cardProgress(featureProgress)).toBe("9 open · 3 of 12 released");
  });
});

describe("openWorkItemCountWithoutFeature", (): void => {
  it("counts the open work items of no feature wherever they are: station, storage, parked tank, spill, ore patch", (): void => {
    const floorSnapshot: FloorSnapshot = {
      line_floors: [
        {
          station_floors: [{ floor_work_items: [strayWorkItem(1, [FEATURE_ID]), strayWorkItem(2, [])] }],
          storage_floor: { stored_work_items: [strayWorkItem(3, []), strayWorkItem(4, [FEATURE_ID])] },
          parked_tank_floors: [{ stray_work_items: [strayWorkItem(5, [])] }],
          spilled_work_items: [strayWorkItem(6, []), strayWorkItem(7, [FEATURE_ID])],
        },
        { station_floors: [], storage_floor: null, parked_tank_floors: [], spilled_work_items: [strayWorkItem(8, [])] },
      ],
      ore_patches: [{ ore_work_items: [oreWorkItem(9, []), oreWorkItem(10, [FEATURE_ID])] }],
    } as unknown as FloorSnapshot;
    // Items 2, 3, 5, 6, 8 and 9.
    expect(openWorkItemCountWithoutFeature(floorSnapshot)).toBe(6);
  });
});
