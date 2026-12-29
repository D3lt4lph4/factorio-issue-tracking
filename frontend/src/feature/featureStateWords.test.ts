import { describe, expect, it } from "vitest";
import type { FeatureProgress } from "../api/generated/FeatureProgress";
import { featureStateWords } from "./featureStateWords";

function featureProgress(counts: { released_work_item_count: number; open_work_item_count: number; not_started_work_item_count: number }): FeatureProgress {
  return { feature_id: "7", title: "Billing", web_url: null, stuck_at: null, ...counts };
}

describe("featureStateWords", (): void => {
  it("names the step a feature is stuck in", (): void => {
    expect(featureStateWords(featureProgress({ released_work_item_count: 1, open_work_item_count: 3, not_started_work_item_count: 1 }), "Review")).toBe("Stuck in Review");
  });

  it("says that a feature has no work item", (): void => {
    expect(featureStateWords(featureProgress({ released_work_item_count: 0, open_work_item_count: 0, not_started_work_item_count: 0 }), null)).toBe("No work item");
  });

  it("says that no open work item of a feature is started", (): void => {
    expect(featureStateWords(featureProgress({ released_work_item_count: 2, open_work_item_count: 3, not_started_work_item_count: 3 }), null)).toBe("Not started");
  });

  it("says that a feature moves when one of its open work items is started", (): void => {
    expect(featureStateWords(featureProgress({ released_work_item_count: 0, open_work_item_count: 3, not_started_work_item_count: 2 }), null)).toBe("Moving");
  });

  it("says that a feature moves when all its work items are released", (): void => {
    expect(featureStateWords(featureProgress({ released_work_item_count: 3, open_work_item_count: 0, not_started_work_item_count: 0 }), null)).toBe("Moving");
  });
});
